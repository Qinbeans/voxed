//! The server over HTTP, for agents that join a person in the window.
//!
//! It listens on 127.0.0.1 only. Every request is checked by [`guard`] before anything else
//! looks at it. Requests stand on their own, without protocol sessions, so agents need not
//! connect again when the window was closed for a while.

mod guard;
mod token;

use std::convert::Infallible;
use std::io::ErrorKind;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use hyper::Request;
use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper_util::rt::{TokioIo, TokioTimer};
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Semaphore;
use tokio::task::JoinHandle;
use tokio_util::sync::{CancellationToken, DropGuard};
use voxed_core::{Error, Result};

pub use token::Token;

use crate::server::VoxedMcp;
use crate::shared::Shared;
use guard::Guard;

/// Used unless something else has it, so that an agent's settings stay valid.
pub const USUAL_PORT: u16 = 47615;
pub const PATH: &str = "/mcp";

const MAX_CONNECTIONS: usize = 64;
/// To send the headers in. Without it, silent connections would use up all there are.
const PATIENCE: Duration = Duration::from_secs(10);
const PAUSE_AFTER_ERROR: Duration = Duration::from_millis(100);

type Service = StreamableHttpService<VoxedMcp, LocalSessionManager>;

/// Serves until it is dropped, which also ends every connection.
pub struct Server {
    address: SocketAddr,
    listening: JoinHandle<()>,
    stop: DropGuard,
}

impl Server {
    /// Start on `port`, or on any free one when that is taken: by another window, say.
    /// Must be called in a tokio runtime.
    pub async fn start(shared: Arc<Shared>, token: Token, port: u16) -> Result<Self> {
        let failed =
            |error: std::io::Error| Error::file(format!("cannot listen for agents: {error}"));
        let listener = match TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await {
            Err(error) if error.kind() == ErrorKind::AddrInUse => {
                TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await
            }
            bound => bound,
        };
        let listener = listener.map_err(failed)?;
        let address = listener.local_addr().map_err(failed)?;

        let stop = CancellationToken::new();
        let config = StreamableHttpServerConfig::default()
            .with_legacy_session_mode(false)
            .with_json_response(true)
            .with_cancellation_token(stop.child_token())
            // The guard has checked both already. This is in case it is ever changed.
            .with_allowed_hosts([format!("127.0.0.1:{}", address.port()), localhost(address)])
            .enforce_origin_validation();
        let service = Service::new(
            move || Ok(VoxedMcp::new(Arc::clone(&shared))),
            Arc::default(),
            config,
        );
        let guard = Arc::new(Guard::new(address, token));
        Ok(Self {
            address,
            listening: tokio::spawn(accept(listener, guard, service, stop.clone())),
            stop: stop.drop_guard(),
        })
    }

    /// Like dropping it, but waits until the port is free again.
    pub async fn stop(self) {
        drop(self.stop);
        // It cannot fail other than by panicking, and then the port is free as well.
        let _ = self.listening.await;
    }

    pub fn address(&self) -> SocketAddr {
        self.address
    }

    pub fn url(&self) -> String {
        format!("http://{}{PATH}", self.address)
    }
}

fn localhost(address: SocketAddr) -> String {
    format!("localhost:{}", address.port())
}

async fn accept(
    listener: TcpListener,
    guard: Arc<Guard>,
    service: Service,
    stop: CancellationToken,
) {
    let free = Arc::new(Semaphore::new(MAX_CONNECTIONS));
    loop {
        let accepted = tokio::select! {
            () = stop.cancelled() => return,
            accepted = listener.accept() => accepted,
        };
        let Ok((stream, _)) = accepted else {
            // Such as too many open files, which waiting may cure.
            tokio::time::sleep(PAUSE_AFTER_ERROR).await;
            continue;
        };
        let Ok(place) = Arc::clone(&free).try_acquire_owned() else {
            continue;
        };
        let (guard, service, stop) = (Arc::clone(&guard), service.clone(), stop.clone());
        tokio::spawn(async move {
            tokio::select! {
                () = stop.cancelled() => {}
                () = talk(stream, guard, service) => {}
            }
            drop(place);
        });
    }
}

async fn talk(stream: TcpStream, guard: Arc<Guard>, service: Service) {
    let answer = service_fn(|request: Request<Incoming>| {
        let refused = guard.check(&request);
        let service = service.clone();
        async move {
            Ok::<_, Infallible>(match refused {
                Err(refusal) => refusal.response(),
                Ok(()) => service.handle(request).await,
            })
        }
    });
    let connection = http1::Builder::new()
        .timer(TokioTimer::new())
        .header_read_timeout(PATIENCE)
        .serve_connection(TokioIo::new(stream), answer);
    // An agent that hangs up halfway is no concern of the person at the window.
    let _ = connection.await;
}
