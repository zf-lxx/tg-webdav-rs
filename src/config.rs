// Configuration for multi-account Telegram WebDAV.

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub name: String,
    pub api_id: i32,
    pub api_hash: String,
    /// Optional phone or session label
    pub phone: Option<String>,
    pub db_dir: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Auth {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub listen: Option<String>,
    pub accounts: Vec<Account>,
    /// Optional basic auth for WebDAV
    pub auth: Option<Auth>,
    /// SQLite metadata path
    pub metadata_db: Option<String>,
    /// In-memory range cache capacity (entries)
    pub cache_size: Option<usize>,
    /// Max concurrent downloads per account
    pub max_concurrent: Option<usize>,
}

impl Config {
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        let text = std::fs::read_to_string(path)?;
        Ok(toml::from_str(&text)?)
    }

    pub fn example() -> String {
        r#"# tg-webdav-rs config example
listen = "0.0.0.0:8080"
metadata_db = "./metadata.db"
cache_size = 256
max_concurrent = 8

[auth]
username = "admin"
password = "change-me"

[[accounts]]
name = "main"
api_id = 12345
api_hash = "yourhash"
phone = "+8613800000000"
db_dir = "./tdlib-data/main"

[[accounts]]
name = "work"
api_id = 67890
api_hash = "anotherhash"
phone = "+8613900000000"
db_dir = "./tdlib-data/work"
"#.to_string()
    }
}
