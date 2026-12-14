use anyhow::Result;
use clap::Parser;
use tracing::info;

mod telegram;
mod vfs;
mod webdav;

#[derive(Parser, Debug)]
#[command(name = "tg-webdav-rs", about = "High-performance Telegram WebDAV server")]
struct Args {
    /// Listen address for WebDAV
    #[arg(long, default_value = "0.0.0.0:8080")]
    listen: String,

    /// Telegram API ID
    #[arg(long, env = "TG_API_ID")]
    api_id: i32,

    /// Telegram API Hash
    #[arg(long, env = "TG_API_HASH")]
    api_hash: String,

    /// Database directory for TDLib
    #[arg(long, default_value = "./tdlib-data")]
    db_dir: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    let args = Args::parse();

    info!("Starting tg-webdav-rs on {} (performance mode: TDLib + parallel)", args.listen);

    // TODO: Initialize TDLib client
    // TODO: Build virtual FS from rules
    // TODO: Start dav-server with custom filesystem

    info!("Skeleton ready. Implement telegram/vfs/webdav modules next.");
    Ok(())
}
