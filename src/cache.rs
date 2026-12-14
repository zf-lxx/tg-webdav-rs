// Simple in-memory LRU cache for hot byte ranges.
// Helps repeated seeks / playback without re-downloading from Telegram.

use bytes::Bytes;
use lru::LruCache;
use std::num::NonZeroUsize;
use std::sync::Mutex;

#[derive(Clone, Debug, Hash, Eq, PartialEq)]
struct CacheKey {
    account: String,
    file_id: i32,
    offset: u64,
    limit: u64,
}

#[derive(Debug)]
pub struct RangeCache {
    inner: Mutex<LruCache<CacheKey, Bytes>>,
}

impl RangeCache {
    pub fn new(capacity: usize) -> Self {
        let cap = NonZeroUsize::new(capacity.max(1)).unwrap();
        Self {
            inner: Mutex::new(LruCache::new(cap)),
        }
    }

    pub fn get(&self, account: &str, file_id: i32, offset: u64, limit: u64) -> Option<Bytes> {
        let key = CacheKey {
            account: account.to_string(),
            file_id,
            offset,
            limit,
        };
        self.inner.lock().unwrap().get(&key).cloned()
    }

    pub fn put(&self, account: &str, file_id: i32, offset: u64, limit: u64, data: Bytes) {
        let key = CacheKey {
            account: account.to_string(),
            file_id,
            offset,
            limit,
        };
        self.inner.lock().unwrap().put(key, data);
    }
}
