use anyhow::Result;
use clap::Parser;
use std::sync::Arc;
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

mod auth;
mod cache;
mod config;
mod scanner;
mod store;
mod telegram;
mod vfs;
mod webdav;

#[derive(Parser, Debug)]
#[command(name = "tg-webdav-rs", about = "High-performance Telegram WebDAV server (multi-account + filters)")]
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

    /// Force re-seed metadata
    #[arg(long)]
    seed: bool,

    /// Phone verification code (for first login)
    #[arg(long)]
    auth_code: Option<String>,

    /// 2FA password (if enabled)
    #[arg(long)]
    auth_password: Option<String>,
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

    info!("tg-webdav-rs starting - multi-account + filters + store + cache + scanner + auth");

    let cfg = if std::path::Path::new(&args.config).exists() {
        let c = config::Config::load(std::path::Path::new(&args.config))?;
        info!("Loaded config from {}", args.config);
        c
    } else if let (Some(id), Some(hash)) = (args.api_id, args.api_hash.clone()) {
        info!("Using single account from env/CLI");
        config::Config {
            listen: Some(args.listen.clone()),
            accounts: vec![config::Account {
                name: "default".to_string(),
                api_id: id,
                api_hash: hash,
                phone: None,
                db_dir: Some(args.db_dir.clone()),
            }],
            auth: None,
            metadata_db: None,
            cache_size: None,
            max_concurrent: None,
        }
    } else {
        anyhow::bail!("No config.toml found and no TG_API_ID/TG_API_HASH provided. See config.example.toml");
    };

    let max_concurrent = cfg.max_concurrent.unwrap_or(8);
    let manager = telegram::AccountManager::new(&cfg.accounts, max_concurrent).await?;

    // Drive auth if code/password provided
    if args.auth_code.is_some() || args.auth_password.is_some() {
        if let Some(client) = manager.default() {
            info!("Driving auth for account {}", client.name);
            let _ = client.auth_step(None).await; // phone
            if let Some(ref code) = args.auth_code {
                let _ = client.auth_step(Some(code)).await;
            }
            if let Some(ref pw) = args.auth_password {
                let _ = client.auth_step(Some(pw)).await;
            }
            info!("Auth step finished, ready={}", client.is_ready().await);
        }
    }

    let store = if let Some(ref db) = cfg.metadata_db {
        Some(Arc::new(store::MetadataStore::open(std::path::Path::new(db))?))
    } else {
        None
    };

    if let Some(ref s) = store {
        scanner::scan_and_seed(s, &manager.names()).await?;
    }

    let range_cache = Arc::new(cache::RangeCache::new(cfg.cache_size.unwrap_or(128)));

    let vfs = vfs::VirtualFs::new(manager.names(), store);
    let listen = cfg.listen.unwrap_or(args.listen);

    webdav::start_server(&listen, manager, vfs, range_cache, cfg.auth).await?;

    Ok(())
}
