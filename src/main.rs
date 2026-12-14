use anyhow::Result;
use clap::Parser;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

mod config;
mod telegram;
mod vfs;
mod webdav;

#[derive(Parser, Debug)]
#[command(name = "tg-webdav-rs", about = "High-performance Telegram WebDAV server (multi-account)")]
struct Args {
    /// Listen address for WebDAV
    #[arg(long, default_value = "0.0.0.0:8080", env = "LISTEN")]
    listen: String,

    /// Path to config.toml (multi-account)
    #[arg(long, default_value = "config.toml")]
    config: String,

    /// Fallback single account API ID (if no config)
    #[arg(long, env = "TG_API_ID")]
    api_id: Option<i32>,

    /// Fallback single account API Hash
    #[arg(long, env = "TG_API_HASH")]
    api_hash: Option<String>,

    /// TDLib database directory base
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

    info!("tg-webdav-rs starting \u2014 multi-account + virtual FS + Range streaming");

    // Load accounts
    let accounts = if std::path::Path::new(&args.config).exists() {
        let cfg = config::Config::load(std::path::Path::new(&args.config))?;
        info!("Loaded config from {}", args.config);
        cfg.accounts
    } else if let (Some(id), Some(hash)) = (args.api_id, args.api_hash) {
        info!("Using single account from env/CLI");
        vec![config::Account {
            name: "default".to_string(),
            api_id: id,
            api_hash: hash,
            phone: None,
            db_dir: Some(args.db_dir.clone()),
        }]
    } else {
        anyhow::bail!("No config.toml found and no TG_API_ID/TG_API_HASH provided. See config.example.toml");
    };

    let manager = telegram::AccountManager::new(&accounts).await?;
    let vfs = vfs::VirtualFs::new(manager.names());

    let listen = args.listen;
    webdav::start_server(&listen, manager, vfs).await?;

    Ok(())
}
