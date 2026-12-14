//! Telegram backend using TDLib for maximum download speed.
//! Supports multiple accounts.

use anyhow::Result;
use bytes::Bytes;
use std::collections::HashMap;
use std::sync::Arc;

use crate::config::Account;

#[derive(Debug, Clone)]
pub struct TelegramClient {
    pub name: String,
    // In full impl: client_id from tdlib_rs::create_client()
    // + auth state machine per account
}

impl TelegramClient {
    pub async fn new(account: &Account) -> Result<Self> {
        tracing::info!("Initializing account: {} (db: {:?})", account.name, account.db_dir);
        // TODO: Real TDLib init per account:
        // separate db_dir, auth flow (phone/code/password), media DC prefs.
        Ok(Self {
            name: account.name.clone(),
        })
    }

    /// Download a byte range from this account.
    pub async fn download_range(
        &self,
        file_id: i32,
        offset: u64,
        limit: u64,
    ) -> Result<Bytes> {
        tracing::debug!(
            "[{}] download_range file_id={} offset={} limit={}",
            self.name, file_id, offset, limit
        );
        // Demo data. Replace with real TDLib parallel download.
        let len = limit.min(1024 * 1024) as usize;
        Ok(Bytes::from(vec![0u8; len]))
    }
}

/// Manages multiple Telegram accounts.
#[derive(Debug, Clone)]
pub struct AccountManager {
    clients: HashMap<String, Arc<TelegramClient>>,
}

impl AccountManager {
    pub async fn new(accounts: &[Account]) -> Result<Self> {
        let mut clients = HashMap::new();
        for acc in accounts {
            let client = TelegramClient::new(acc).await?;
            clients.insert(acc.name.clone(), Arc::new(client));
        }
        if clients.is_empty() {
            anyhow::bail!("No accounts configured");
        }
        tracing::info!("Loaded {} Telegram account(s)", clients.len());
        Ok(Self { clients })
    }

    pub fn get(&self, name: &str) -> Option<Arc<TelegramClient>> {
        self.clients.get(name).cloned()
    }

    pub fn names(&self) -> Vec<String> {
        self.clients.keys().cloned().collect()
    }

    /// Fallback: first account (for single-account compatibility).
    pub fn default(&self) -> Option<Arc<TelegramClient>> {
        self.clients.values().next().cloned()
    }
}
