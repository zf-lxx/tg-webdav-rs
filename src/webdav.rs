//! WebDAV server using dav-server with custom filesystem.
//! Critical for playback: proper HTTP Range request support and streaming.

use anyhow::Result;
use crate::telegram::TelegramClient;
use crate::vfs::VirtualFs;

pub async fn start_server(listen: &str, _tg: TelegramClient, _vfs: VirtualFs) -> Result<()> {
    // TODO: Implement dav_server::fs::DavFileSystem trait for TelegramFs
    // that maps paths via VirtualFs and streams ranges via TelegramClient::download_range

    tracing::info!("WebDAV server stub ready on {} (Range + streaming ready for impl)", listen);

    // Placeholder: keep process alive
    tokio::signal::ctrl_c().await?;
    Ok(())
}
