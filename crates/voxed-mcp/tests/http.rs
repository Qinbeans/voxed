//! The server the window runs, over real connections: who gets in, and working on one project
//! with a person.

use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::path::Path;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use tokio::runtime::Runtime;
use voxed_core::editor::Author;
use voxed_core::operations::Operation;
use voxed_core::session::Session;
use voxed_mcp::http::{Server, Token};
use voxed_mcp::shared::{AgentChange, Shared};

struct Window {
    shared: Arc<Shared>,
    server: Server,
    token: Token,
    changes: Receiver<AgentChange>,
    runtime: Runtime,
}

impl Window {
    /// A window with a new project, in `folder`.
    fn open(folder: &Path) -> Self {
        let mut session = Session::new(folder).unwrap();
        session.create_untitled(false).unwrap();
        let (sender, changes) = channel();
        let sender = Mutex::new(sender);
        let shared = Arc::new(Shared::watched(session, move |change| {
            sender.lock().unwrap().send(change).unwrap();
        }));
        let runtime = Runtime::new().unwrap();
        let token = Token::random().unwrap();
        let start = Server::start(Arc::clone(&shared), token.clone(), 0);
        Self {
            server: runtime.block_on(start).unwrap(),
            shared,
            token,
            changes,
            runtime,
        }
    }

    fn host(&self) -> String {
        self.server.address().to_string()
    }

    /// Send exactly these headers. Returns the status and the body.
    fn post(&self, path: &str, headers: &[(&str, &str)], body: &str) -> (u16, String) {
        let mut stream = TcpStream::connect(self.server.address()).unwrap();
        let mut request = format!("POST {path} HTTP/1.1\r\n");
        for (name, value) in headers {
            request += &format!("{name}: {value}\r\n");
        }
        request += &format!(
            "Content-Type: application/json\r\nAccept: application/json, text/event-stream\r\n\
             Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(request.as_bytes()).unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        let (head, body) = answer.split_once("\r\n\r\n").unwrap();
        let status = head.split(' ').nth(1).unwrap().parse().unwrap();
        (status, body.to_owned())
    }

    fn request(&self, method: &str, params: Value) -> Value {
        let body = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params});
        let bearer = format!("Bearer {}", self.token.reveal());
        let headers = [("Host", &*self.host()), ("Authorization", &*bearer)];
        let (status, answer) = self.post("/mcp", &headers, &body.to_string());
        assert_eq!(status, 200, "{answer}");
        serde_json::from_str::<Value>(&answer).unwrap()["result"].clone()
    }

    fn call(&self, tool: &str, arguments: Value) -> Result<Value, String> {
        let result = self.request("tools/call", json!({"name": tool, "arguments": arguments}));
        if result["isError"] == true {
            return Err(result["content"][0]["text"].as_str().unwrap().to_owned());
        }
        Ok(result["structuredContent"].clone())
    }

    fn person(&self, operation: Value) {
        let operations = [Operation::read(operation).unwrap()];
        let work = |session: &mut Session| session.apply(Author::Person, &operations);
        self.shared.by_person(work).unwrap();
    }
}

fn a_box(id: &str) -> Value {
    json!({"op": "add_shape", "id": id, "kind": "box", "color": "steel", "at": [0, 0, 0], "size": [2, 2, 2]})
}

fn without_op(mut operation: Value) -> Value {
    operation.as_object_mut().unwrap().remove("op");
    operation
}

#[test]
fn only_programs_with_the_token_get_in() {
    let folder = tempfile::tempdir().unwrap();
    let window = Window::open(folder.path());
    let host = window.host();
    let port = window.server.address().port();
    let bearer = format!("Bearer {}", window.token.reveal());
    let list = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {}});
    let status = |path: &str, headers: &[(&str, &str)]| {
        let (status, body) = window.post(path, headers, &list.to_string());
        assert!(!body.contains(window.token.reveal()));
        status
    };

    let good = [("Host", &*host), ("Authorization", &*bearer)];
    assert_eq!(status("/mcp", &good), 200);
    let named = format!("localhost:{port}");
    assert_eq!(status("/mcp", &[("Host", &named), good[1]]), 200);
    assert_eq!(status("/", &good), 404);

    // No token, a wrong one, half of one, and the right one twice or in the wrong place.
    assert_eq!(status("/mcp", &good[..1]), 401);
    let other = format!("Bearer {}", Token::random().unwrap().reveal());
    let half = &bearer[..40];
    for wrong in [&*other, half, "Bearer ", "Bearer", window.token.reveal()] {
        assert_eq!(status("/mcp", &[good[0], ("Authorization", wrong)]), 401);
    }
    assert_eq!(status("/mcp", &[good[0], good[1], good[1]]), 401);
    let query = format!("/mcp?token={}", window.token.reveal());
    assert_eq!(status(&query, &good[..1]), 401);

    // A web page, even with the token; and a domain that was pointed at this machine.
    let own = format!("http://{host}");
    for origin in ["https://example.com", "null", &own, ""] {
        assert_eq!(status("/mcp", &[good[0], good[1], ("Origin", origin)]), 403);
    }
    for host in [
        "example.com",
        &format!("example.com:{port}"),
        "127.0.0.1",
        "",
    ] {
        assert_eq!(status("/mcp", &[("Host", host), good[1]]), 403);
    }
}

#[test]
fn it_listens_on_this_machine_only_and_stops_when_dropped() {
    let folder = tempfile::tempdir().unwrap();
    let window = Window::open(folder.path());
    let address = window.server.address();
    assert!(address.ip().is_loopback());
    // A second window finds the port taken and gets another.
    let second = Server::start(
        Arc::clone(&window.shared),
        window.token.clone(),
        address.port(),
    );
    let second = window.runtime.block_on(second).unwrap();
    assert_ne!(second.address(), address);

    // An idle connection ends too, not only the listening.
    let mut idle = TcpStream::connect(address).unwrap();
    drop(window.server);
    assert_eq!(idle.read(&mut [0; 1]).unwrap_or(0), 0);
    window.runtime.block_on(async {
        while tokio::net::TcpStream::connect(address).await.is_ok() {
            tokio::task::yield_now().await;
        }
    });
}

#[test]
fn a_token_does_not_show_itself() {
    let token = Token::random().unwrap();
    assert!(!format!("{token:?}").contains(token.reveal()));
    assert_eq!(Token::parse(token.reveal()), Some(token.clone()));
    assert_eq!(Token::parse(&token.reveal()[1..]), None);
    assert_ne!(token, Token::random().unwrap());
}

#[test]
fn the_window_hears_of_each_change_and_can_replay_a_batch() {
    let folder = tempfile::tempdir().unwrap();
    let window = Window::open(folder.path());
    let info = window.request(
        "initialize",
        json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "t", "version": "0"}}),
    );
    assert!(info["instructions"].as_str().unwrap().contains("window"));

    window.call("add_shape", without_op(a_box("one"))).unwrap();
    let change = window.changes.try_recv().unwrap();
    assert_eq!((change.number, change.tool), (1, "add_shape"));
    assert_eq!(change.difference.added, ["one"]);
    assert!(change.steps.is_empty());

    let batch = json!({"operations": [
        a_box("two"),
        {"op": "edit_shape", "id": "one", "move_by": [5, 0, 0]},
        a_box("three"),
    ]});
    window.call("batch", batch).unwrap();
    let change = window.changes.try_recv().unwrap();
    assert_eq!(change.steps, [["two"], ["one"], ["three"]]);
    let count = |step| {
        let project = window.shared.replayed(change.number, step);
        project.map(|project| project.shapes().count())
    };
    assert_eq!([count(0), count(1), count(2)], [Some(2), Some(2), Some(3)]);
    assert_eq!(count(3), None);

    // Looking changes nothing, and neither does a mistake.
    window.call("list_shapes", json!({})).unwrap();
    window
        .call("remove_shape", json!({"id": "nothing"}))
        .unwrap_err();
    assert!(window.changes.try_recv().is_err());

    // A long batch is replayed in few steps, and an old one not at all.
    let many: Vec<Value> = (0..100).map(|n| a_box(&format!("b{n}"))).collect();
    window.call("batch", json!({"operations": many})).unwrap();
    assert_eq!(window.changes.try_recv().unwrap().steps.len(), 20);
    assert_eq!(count(0), None);
}

#[test]
fn agents_and_a_person_share_one_history() {
    let folder = tempfile::tempdir().unwrap();
    let window = Window::open(folder.path());
    window.call("add_shape", without_op(a_box("lid"))).unwrap();
    window.person(json!({"op": "edit_shape", "id": "lid", "size": [2, 2, 9]}));

    // The agent hears once what the person did, and cannot undo it.
    let refused = window.call("undo", json!({})).unwrap_err();
    assert!(refused.contains("person"), "{refused}");
    let told = window.call("describe_project", json!({})).unwrap();
    assert_eq!(told["meanwhile"], json!(["changed lid"]));
    let again = window.call("describe_project", json!({})).unwrap();
    assert!(again.get("meanwhile").is_none());

    // Both change the same shape: each only what it says, the later one last.
    window
        .call("edit_shape", json!({"id": "lid", "color": "rust"}))
        .unwrap();
    let shapes = window.call("list_shapes", json!({})).unwrap();
    assert_eq!(shapes["shapes"][0]["size"], json!([2, 2, 9]));
    assert_eq!(shapes["shapes"][0]["color"], "rust");

    // The person may undo the agent's change, and the agent may not bring it back.
    let undo = |session: &mut Session| session.undo(Author::Person, 1);
    window.shared.by_person(undo).unwrap();
    window.call("redo", json!({})).unwrap_err();
    let shapes = window.call("list_shapes", json!({})).unwrap();
    assert_eq!(shapes["shapes"][0]["color"], "steel");
}

#[test]
fn unsaved_work_in_the_window_is_never_lost() {
    let folder = tempfile::tempdir().unwrap();
    let window = Window::open(folder.path());
    window.person(a_box("mine"));
    let new = json!({"file": "new.voxed.json", "discard": true});
    let refused = window.call("create_project", new.clone()).unwrap_err();
    assert!(refused.contains("unsaved"), "{refused}");

    window
        .call("save_project", json!({"file": "mine.voxed.json"}))
        .unwrap();
    // Not while the person is dragging something either.
    let drag = [
        Operation::read(json!({"op": "edit_shape", "id": "mine", "move_by": [1, 0, 0]})).unwrap(),
    ];
    window
        .shared
        .with(|session| session.try_out(&drag))
        .unwrap();
    window.call("create_project", new.clone()).unwrap_err();
    window
        .shared
        .with(|session| session.finish_trial(false))
        .unwrap();

    window.call("create_project", new).unwrap();
    assert!(window.changes.iter().take(2).last().unwrap().opened);
    window
        .call("open_project", json!({"file": "mine.voxed.json"}))
        .unwrap();
    let shapes = window.call("list_shapes", json!({})).unwrap();
    assert_eq!(shapes["shapes"][0]["id"], "mine");
    // Still only inside the project's folder.
    let outside = window.call("open_project", json!({"file": "../x.voxed.json"}));
    assert!(outside.unwrap_err().contains("OUTSIDE_FOLDER"));
}
