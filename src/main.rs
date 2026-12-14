use anyhow::Result;
use clap::Parser;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

mod telegram;
mod vfs;
mod webdav;

#[derive(Parser, Debug)]
#[command(name = "tg-webdav-rs", about = "High-performance Telegram WebDAV server (TDLib + Range streaming)")]
struct Args {
    /// Listen address for WebDAV
    #[arg(long, default_value = "0.0.0.0:8080", env = "LISTEN")]
    listen: String,

    /// Telegram API ID
    #[arg(long, env = "TG_API_ID")]
    api_id: i32,

    /// Telegram API Hash
    #[arg(long, env = "TG_API_HASH")]
    api_hash: String,

    /// TDLib database directory
    #[arg(long, default_value = "./tdlib-data", env = "TDLIB_DB")]
    db_dir: String,

    /// Log level
    #[arg(long, default_value = "info", env = "RUST_LOG")]
    log_level: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    let level = args.log_level.parse::<Level>().unwrap_or(Level::INFO);
    let subscriber = FmtSubscriber::builder()
        .with_max_level(level)
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    info!("tg-webdav-rs starting — performance mode: TDLib media-DC + parallel + Range");
    info!("Listen: {} | DB: {}", args.listen, args.db_dir);

    let tg = telegram::TelegramClient::new(args.api_id, &args.api_hash, &args.db_dir).await?;
    let vfs = vfs::VirtualFs::new();

    webdav::start_server(&args.listen, tg, vfs).await?;

    Ok(())
}
