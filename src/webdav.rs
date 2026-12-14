//! WebDAV server using dav-server with custom filesystem.
//! Critical for playback: proper HTTP Range request support and streaming.

use anyhow::Result;
use dav_server::DavHandler;

pub async fn start_server(listen: &str) -> Result<()> {
    // TODO: Build DavHandler with custom Filesystem impl that delegates to VFS + TelegramClient
    // Ensure open() returns a stream that supports partial reads via download_range

    let _handler = DavHandler::builder()
        // .filesystem(Box::new(TelegramFs { ... }))
        .build_handler();

    // TODO: Serve with hyper / axum / etc.
    tracing::info!("WebDAV server stub ready on {}", listen);
    Ok(())
}
