//! `voxed mcp`: the server over stdio.
//!
//! stdout carries the protocol, so nothing else may be printed there. Every path an agent
//! gives is kept inside one folder by `voxed_core::files::Workspace`.

use std::path::Path;
use std::sync::Arc;

use rmcp::ServiceExt as _;
use voxed_core::session::Session;
use voxed_core::{Error, Result};

use crate::server::VoxedMcp;
use crate::shared::Shared;

/// Serve on stdin and stdout until the client goes away.
pub fn serve(root: &Path) -> Result<()> {
    let server = VoxedMcp::new(Arc::new(Shared::alone(Session::new(root)?)));
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| Error::file(format!("could not start the runtime: {error}")))?;
    runtime.block_on(async {
        let failed = |error: String| Error::file(format!("the MCP server failed: {error}"));
        let service = server
            .serve(rmcp::transport::stdio())
            .await
            .map_err(|error| failed(error.to_string()))?;
        service
            .waiting()
            .await
            .map(|_| ())
            .map_err(|error| failed(error.to_string()))
    })
}
