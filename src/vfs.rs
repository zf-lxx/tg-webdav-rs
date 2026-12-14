//! Virtual filesystem that generates directory structure on demand
//! according to configurable rules (e.g. channel/video/YYYY-MM-DD/).

use anyhow::Result;
use std::path::Path;

#[derive(Clone)]
pub struct VirtualFs {
    // metadata index, rules, etc.
}

impl VirtualFs {
    pub fn new() -> Self {
        Self {}
    }

    /// List children of a virtual path (for PROPFIND).
    pub async fn list(&self, _path: &Path) -> Result<Vec<String>> {
        // TODO: Apply rules + query Telegram metadata
        Ok(vec![])
    }

    /// Resolve a virtual path to a Telegram file_id (or directory).
    pub async fn resolve(&self, _path: &Path) -> Result<Option<i32>> {
        // TODO
        Ok(None)
    }
}
