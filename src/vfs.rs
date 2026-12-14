// Virtual filesystem with multi-filter support + optional SQLite metadata.
// Path segments can be filters: type:video, size:>100MB, date:2024-12, etc.

use anyhow::Result;
use std::path::Path;
use std::sync::Arc;

use crate::store::MetadataStore;

#[derive(Clone, Debug)]
struct Filters {
    file_type: Option<String>,
    min_size: Option<u64>,
    max_size: Option<u64>,
    date_prefix: Option<String>,
}

impl Filters {
    fn parse(parts: &[&str]) -> Self {
        let mut f = Filters {
            file_type: None,
            min_size: None,
            max_size: None,
            date_prefix: None,
        };
        for part in parts {
            if let Some(rest) = part.strip_prefix("type:") {
                f.file_type = Some(rest.to_string());
            } else if let Some(rest) = part.strip_prefix("size:") {
                if let Some(n) = rest.strip_prefix(">") {
                    f.min_size = parse_size(n);
                } else if let Some(n) = rest.strip_prefix("<") {
                    f.max_size = parse_size(n);
                } else if rest.contains('-') {
                    let mut sp = rest.split('-');
                    if let (Some(a), Some(b)) = (sp.next(), sp.next()) {
                        f.min_size = parse_size(a);
                        f.max_size = parse_size(b);
                    }
                }
            } else if let Some(rest) = part.strip_prefix("date:") {
                f.date_prefix = Some(rest.to_string());
            }
        }
        f
    }
}

fn parse_size(s: &str) -> Option<u64> {
    let s = s.trim().to_lowercase();
    if s.ends_with("gb") {
        s.trim_end_matches("gb").parse::<f64>().ok().map(|n| (n * 1024.0 * 1024.0 * 1024.0) as u64)
    } else if s.ends_with("mb") {
        s.trim_end_matches("mb").parse::<f64>().ok().map(|n| (n * 1024.0 * 1024.0) as u64)
    } else if s.ends_with("kb") {
        s.trim_end_matches("kb").parse::<f64>().ok().map(|n| (n * 1024.0) as u64)
    } else {
        s.parse().ok()
    }
}

#[derive(Clone)]
pub struct VirtualFs {
    accounts: Vec<String>,
    store: Option<Arc<MetadataStore>>,
}

impl VirtualFs {
    pub fn new(accounts: Vec<String>, store: Option<Arc<MetadataStore>>) -> Self {
        Self { accounts, store }
    }

    pub async fn list(&self, path: &Path) -> Result<Vec<(String, bool, u64)>> {
        let p = path.to_string_lossy();
        let p = p.trim_matches('/');

        if p.is_empty() {
            return Ok(self.accounts.iter().map(|n| (n.clone(), true, 0)).collect());
        }

        let parts: Vec<&str> = p.split('/').filter(|s| !s.is_empty()).collect();

        if parts.len() == 1 && self.accounts.iter().any(|a| a == parts[0]) {
            return Ok(vec![
                ("channels".to_string(), true, 0),
                ("filters".to_string(), true, 0),
                ("type:video".to_string(), true, 0),
                ("type:document".to_string(), true, 0),
                ("type:photo".to_string(), true, 0),
            ]);
        }

        if parts.len() >= 2 && parts[1] == "filters" {
            return Ok(vec![
                ("type:video".to_string(), true, 0),
                ("type:document".to_string(), true, 0),
                ("type:photo".to_string(), true, 0),
                ("type:audio".to_string(), true, 0),
                ("size:>100MB".to_string(), true, 0),
                ("size:<50MB".to_string(), true, 0),
                ("date:2024-12".to_string(), true, 0),
                ("date:2024".to_string(), true, 0),
            ]);
        }

        let filters = Filters::parse(&parts);
        let account = parts.first().copied().unwrap_or("");

        // Prefer real metadata if available
        if let Some(store) = &self.store {
            if let Ok(metas) = store.query(
                account,
                None,
                filters.file_type.as_deref(),
                filters.min_size,
                filters.max_size,
                filters.date_prefix.as_deref(),
            ) {
                if !metas.is_empty() {
                    return Ok(metas.into_iter().map(|m| (m.name, false, m.size)).collect());
                }
            }
        }

        // Demo fallback
        let mut files = vec![
            ("sample-video-2024-12-14.mp4".to_string(), false, 50 * 1024 * 1024),
            ("large-movie-2024-12-13.mkv".to_string(), false, 800 * 1024 * 1024),
            ("doc-2024-12-14.pdf".to_string(), false, 2 * 1024 * 1024),
            ("photo-2024-11-01.jpg".to_string(), false, 5 * 1024 * 1024),
            ("small-clip-2024-12-15.mp4".to_string(), false, 10 * 1024 * 1024),
        ];

        files.retain(|(name, _, size)| {
            if let Some(ref t) = filters.file_type {
                let ok = match t.as_str() {
                    "video" => name.ends_with(".mp4") || name.ends_with(".mkv"),
                    "document" => name.ends_with(".pdf") || name.ends_with(".zip"),
                    "photo" => name.ends_with(".jpg") || name.ends_with(".png"),
                    "audio" => name.ends_with(".mp3") || name.ends_with(".flac"),
                    _ => true,
                };
                if !ok { return false; }
            }
            if let Some(min) = filters.min_size {
                if *size < min { return false; }
            }
            if let Some(max) = filters.max_size {
                if *size > max { return false; }
            }
            if let Some(ref d) = filters.date_prefix {
                if !name.contains(d) { return false; }
            }
            true
        });

        if parts.len() <= 3 {
            let mut dirs = vec![
                ("type:video".to_string(), true, 0),
                ("size:>100MB".to_string(), true, 0),
                ("date:2024-12".to_string(), true, 0),
            ];
            dirs.extend(files);
            Ok(dirs)
        } else {
            Ok(files)
        }
    }

    pub async fn resolve(&self, path: &Path) -> Result<Option<(bool, u64, Option<(String, i32)>)>> {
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
