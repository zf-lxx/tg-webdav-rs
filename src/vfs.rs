// Virtual filesystem that generates directory structure on demand
// according to configurable rules (e.g. account/channel/video/YYYY-MM-DD/).
// Multi-account: top-level dirs are account names.

use anyhow::Result;
use std::path::Path;

#[derive(Clone)]
pub struct VirtualFs {
    accounts: Vec<String>,
}

impl VirtualFs {
    pub fn new(accounts: Vec<String>) -> Self {
        Self { accounts }
    }

    pub async fn list(&self, path: &Path) -> Result<Vec<(String, bool, u64)>> {
        let p = path.to_string_lossy();
        let p = p.trim_matches('/');

        if p.is_empty() {
            // Root: one directory per account
            return Ok(self.accounts.iter().map(|n| (n.clone(), true, 0)).collect());
        }

        let parts: Vec<&str> = p.split('/').filter(|s| !s.is_empty()).collect();

        // Account level: show demo channels under each account
        if parts.len() == 1 && self.accounts.iter().any(|a| a == parts[0]) {
            return Ok(vec![
                ("demo-channel".to_string(), true, 0),
                ("videos".to_string(), true, 0),
            ]);
        }

        match parts.as_slice() {
            [account, "demo-channel"] | [account, "videos"] if self.accounts.iter().any(|a| a == *account) => {
                Ok(vec![
                    ("2024-12-14".to_string(), true, 0),
                    ("2024-12-13".to_string(), true, 0),
                ])
            }
            [account, _, date] if self.accounts.iter().any(|a| a == *account) => Ok(vec![
                (format!("sample-{}.mp4", date), false, 1024 * 1024 * 50),
                (format!("clip-{}.mkv", date), false, 1024 * 1024 * 200),
            ]),
            _ => Ok(vec![]),
        }
    }

    pub async fn resolve(&self, path: &Path) -> Result<Option<(bool, u64, Option<(String, i32)>)>> {
        // Returns (is_dir, size, Some((account_name, file_id)))
        let p = path.to_string_lossy();
        let p = p.trim_matches('/');
        if p.is_empty() {
            return Ok(Some((true, 0, None)));
        }

        let parent = Path::new(&p).parent().unwrap_or(Path::new(""));
        let list = self.list(parent).await?;
        let name = Path::new(p).file_name().and_then(|n| n.to_str()).unwrap_or("");
        if let Some((_n, is_dir, size)) = list.iter().find(|(n, _, _)| n == name) {
            if !*is_dir {
                // Extract account from path
                let account = p.split('/').next().unwrap_or("default").to_string();
                Ok(Some((*is_dir, *size, Some((account, 12345)))))
            } else {
                Ok(Some((*is_dir, *size, None)))
            }
        } else {
            Ok(None)
        }
    }
}
