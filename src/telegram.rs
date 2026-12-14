//! Telegram backend using TDLib for maximum download speed.
//!
//! TDLib provides:
//! - Native media-only DC connections
//! - Efficient parallel chunk downloads
//! - Built-in flood-wait handling
//! - Official client optimizations

use anyhow::Result;
use bytes::Bytes;

#[derive(Debug, Clone)]
pub struct TelegramClient {
    // In full impl: client_id from tdlib_rs::create_client()
    // + auth state machine
}

impl TelegramClient {
    pub async fn new(_api_id: i32, _api_hash: &str, _db_dir: &str) -> Result<Self> {
        // TODO: Real TDLib init:
        // let client_id = tdlib_rs::create_client();
        // set parameters, handle auth states (phone, code, password),
        // enable media DC preferences if available.
        tracing::info!("TDLib client stub ready (wire real tdlib-rs auth for production)");
        Ok(Self {})
    }

    /// Download a byte range. In real impl uses tdlib_rs::functions::download_file
    /// with offset/limit + priority, or get local path after download.
    pub async fn download_range(
        &self,
        file_id: i32,
        offset: u64,
        limit: u64,
    ) -> Result<Bytes> {
        tracing::debug!("download_range file_id={} offset={} limit={}", file_id, offset, limit);
        // Demo: return zeros. Replace with real TDLib parallel download.
        let len = limit.min(1024 * 1024) as usize; // cap for demo
        Ok(Bytes::from(vec![0u8; len]))
    }
}
