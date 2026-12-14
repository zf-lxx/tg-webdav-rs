// Virtual filesystem that generates directory structure on demand
// according to configurable rules (e.g. channel/video/YYYY-MM-DD/).

use anyhow::Result;
use std::path::Path;

#[derive(Clone)]
pub struct VirtualFs {
    // In real impl: metadata index from Telegram channels
    // For now: demo structure
}

impl VirtualFs {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn list(&self, path: &Path) -> Result<Vec<(String, bool, u64)>> {
        // Returns (name, is_dir, size)
        let p = path.to_string_lossy();
        let p = p.trim_matches('/');

        if p.is_empty() {
            // Root: channels
            return Ok(vec![
                ("demo-channel".to_string(), true, 0),
                ("another-channel".to_string(), true, 0),
            ]);
        }

        let parts: Vec<&str> = p.split('/').filter(|s| !s.is_empty()).collect();

        match parts.as_slice() {
            ["demo-channel"] => Ok(vec![
                ("video".to_string(), true, 0),
                ("document".to_string(), true, 0),
            ]),
            ["demo-channel", "video"] => Ok(vec![
                ("2024-12-14".to_string(), true, 0),
                ("2024-12-13".to_string(), true, 0),
            ]),
            ["demo-channel", "video", date] => Ok(vec![
                (format!("sample-video-{}.mp4", date), false, 1024 * 1024 * 50), // 50MB
                (format!("another-{}.mkv", date), false, 1024 * 1024 * 200),
            ]),
            _ => Ok(vec![]),
        }
    }

    pub async fn resolve(&self, path: &Path) -> Result<Option<(bool, u64, Option<i32>)>> {
        // (is_dir, size, file_id)
        let p = path.to_string_lossy();
        let p = p.trim_matches('/');
        if p.is_empty() {
            return Ok(Some((true, 0, None)));
        }

        let parent = Path::new(&p).parent().unwrap_or(Path::new(""));
        let list = self.list(parent).await?;
        let name = Path::new(p).file_name().and_then(|n| n.to_str()).unwrap_or("");
        if let Some((_n, is_dir, size)) = list.iter().find(|(n, _, _)| n == name) {
            let file_id = if !*is_dir { Some(12345) } else { None }; // demo file_id
            Ok(Some((*is_dir, *size, file_id)))
        } else {
            Ok(None)
        }
    }
}
