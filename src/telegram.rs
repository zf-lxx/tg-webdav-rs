//! Telegram backend using TDLib for maximum download speed.
//! Supports multiple accounts. Real TDLib is behind the `tdlib` feature.

use anyhow::Result;
use bytes::Bytes;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Semaphore;

use crate::config::Account;

#[derive(Debug, Clone)]
pub struct TelegramClient {
    pub name: String,
    api_id: i32,
    api_hash: String,
    db_dir: String,
    /// Concurrency limiter for downloads from this account.
    limiter: Arc<Semaphore>,
    #[cfg(feature = "tdlib")]
    client_id: i32,
}

impl TelegramClient {
    pub async fn new(account: &Account, max_concurrent: usize) -> Result<Self> {
        let db_dir = account.db_dir.clone().unwrap_or_else(|| format!("./tdlib-data/{}", account.name));
        tracing::info!("Initializing account: {} (db: {})", account.name, db_dir);

        #[cfg(feature = "tdlib")]
        let client_id = {
            // Real TDLib init would go here:
            // let client_id = tdlib_rs::create_client();
            // set_tdlib_parameters, auth state machine (phone/code/password), etc.
            tracing::info!("[{}] TDLib client created (feature enabled)", account.name);
            0 // placeholder
        };

        #[cfg(not(feature = "tdlib"))]
        tracing::info!("[{}] Running in demo mode (enable `tdlib` feature for real downloads)", account.name);

        Ok(Self {
            name: account.name.clone(),
            api_id: account.api_id,
            api_hash: account.api_hash.clone(),
            db_dir,
            limiter: Arc::new(Semaphore::new(max_concurrent.max(1))),
            #[cfg(feature = "tdlib")]
            client_id,
        })
    }

    /// Download a byte range from this account.
    /// With `tdlib` feature this would call downloadFile + parallel chunk reads.
    pub async fn download_range(
        &self,
        file_id: i32,
        offset: u64,
        limit: u64,
    ) -> Result<Bytes> {
        let _permit = self.limiter.acquire().await?;
        tracing::debug!(
            "[{}] download_range file_id={} offset={} limit={}",
            self.name, file_id, offset, limit
        );

        #[cfg(feature = "tdlib")]
        {
            // Real implementation:
            // 1. downloadFile with priority / offset
            // 2. readFilePart in parallel chunks from media DC
            // 3. handle flood waits
            tracing::debug!("[{}] TDLib download (not yet wired)", self.name);
        }

        // Demo fallback (always works)
        let len = limit.min(1024 * 1024) as usize;
        Ok(Bytes::from(vec![0u8; len]))
    }

    /// Placeholder for channel history scan.
    /// With TDLib: getChatHistory / searchMessages -> upsert into MetadataStore.
    pub async fn scan_channel(&self, channel: &str) -> Result<Vec<(i64, String, u64, String)>> {
        tracing::info!("[{}] scanning channel {}", self.name, channel);
        #[cfg(feature = "tdlib")]
        {
            // Real: resolve chat, paginate history, extract document/video messages
        }
        Ok(vec![])
    }
}

/// Manages multiple Telegram accounts.
#[derive(Debug, Clone)]
pub struct AccountManager {
    clients: HashMap<String, Arc<TelegramClient>>,
}

impl AccountManager {
    pub async fn new(accounts: &[Account], max_concurrent: usize) -> Result<Self> {
        let mut clients = HashMap::new();
        for acc in accounts {
            let client = TelegramClient::new(acc, max_concurrent).await?;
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

    pub fn default(&self) -> Option<Arc<TelegramClient>> {
        self.clients.values().next().cloned()
    }
}
