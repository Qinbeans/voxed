//! Letting agents work on the project in the window: the MCP server over HTTP, switched on
//! and off by the person, and what is remembered about it.

mod settings;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::Serialize;
use tauri::async_runtime::Mutex;
use voxed_core::Result;
use voxed_mcp::http::{Server, Token, USUAL_PORT};
use voxed_mcp::shared::Shared;

use settings::Settings;

const SETTINGS_FILE: &str = "agents.json";

pub struct Agents {
    shared: Arc<Shared>,
    file: PathBuf,
    state: Mutex<State>,
}

struct State {
    settings: Settings,
    /// Runs until it is dropped.
    server: Option<Server>,
}

/// For the person at the window. It holds the token, so it is never logged.
#[derive(Serialize)]
pub struct Status {
    /// Where agents connect, while the server is on.
    url: Option<String>,
    token: String,
    /// Whether the address is the same each time, so that agents can keep their settings.
    usual: bool,
}

impl Agents {
    /// Nothing runs yet; see [`Self::resume`].
    pub fn new(shared: Arc<Shared>, folder: &Path) -> Result<Self> {
        let file = folder.join(SETTINGS_FILE);
        Ok(Self {
            shared,
            state: Mutex::new(State {
                settings: Settings::read(&file)?,
                server: None,
            }),
            file,
        })
    }

    /// Start the server if the person left it on last time.
    pub async fn resume(&self) -> Result<()> {
        let mut state = self.state.lock().await;
        if state.settings.enabled {
            state.server = Some(self.start(&state.settings.token).await?);
        }
        Ok(())
    }

    pub async fn status(&self) -> Status {
        self.state.lock().await.status()
    }

    pub async fn switch(&self, on: bool) -> Result<Status> {
        let mut state = self.state.lock().await;
        if !on {
            state.server = None;
        } else if state.server.is_none() {
            state.server = Some(self.start(&state.settings.token).await?);
        }
        state.settings.enabled = on;
        self.remember(&state.settings);
        Ok(state.status())
    }

    /// Shut out everybody who has the old token.
    pub async fn renew_token(&self) -> Result<Status> {
        let mut state = self.state.lock().await;
        state.settings.token = Token::random()?;
        self.remember(&state.settings);
        if let Some(old) = state.server.take() {
            let port = old.address().port();
            old.stop().await;
            state.server = Some(
                Server::start(Arc::clone(&self.shared), state.settings.token.clone(), port).await?,
            );
        }
        Ok(state.status())
    }

    async fn start(&self, token: &Token) -> Result<Server> {
        let server = Server::start(Arc::clone(&self.shared), token.clone(), USUAL_PORT).await?;
        log::info!("agents can connect at {}", server.url());
        Ok(server)
    }

    /// Not being able to is no reason to stop: it works until the window is closed.
    fn remember(&self, settings: &Settings) {
        if let Err(error) = settings.write(&self.file) {
            log::warn!("the agent settings could not be saved: {error}");
        }
    }
}

impl State {
    fn status(&self) -> Status {
        let port = self.server.as_ref().map(|server| server.address().port());
        Status {
            url: self.server.as_ref().map(Server::url),
            token: self.settings.token.reveal().to_owned(),
            usual: port.is_none_or(|port| port == USUAL_PORT),
        }
    }
}
