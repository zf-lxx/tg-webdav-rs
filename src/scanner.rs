// Channel scanner: populates the SQLite metadata store.
// In production this would call TDLib getChatHistory / searchMessages.
// Currently seeds realistic demo data so filters work immediately.

use anyhow::Result;
use std::sync::Arc;

use crate::store::{FileMeta, MetadataStore};

pub async fn scan_and_seed(store: &Arc<MetadataStore>, accounts: &[String]) -> Result<()> {
    tracing::info!("Scanning / seeding metadata for {} account(s)...", accounts.len());

    // Check if already seeded
    if let Ok(existing) = store.query(accounts.first().unwrap_or(&"".to_string()), None, None, None, None, None) {
        if !existing.is_empty() {
            tracing::info!("Metadata already present, skip seed");
            return Ok(());
        }
    }

    let demo = vec![
        FileMeta {
            account: accounts.first().cloned().unwrap_or_else(|| "main".into()),
            channel: "demo-channel".into(),
            file_id: 1001,
            name: "sample-video-2024-12-14.mp4".into(),
            size: 50 * 1024 * 1024,
            mime: Some("video/mp4".into()),
            date: "2024-12-14".into(),
            msg_id: 1,
        },
        FileMeta {
            account: accounts.first().cloned().unwrap_or_else(|| "main".into()),
            channel: "demo-channel".into(),
            file_id: 1002,
            name: "large-movie-2024-12-13.mkv".into(),
            size: 800 * 1024 * 1024,
            mime: Some("video/x-matroska".into()),
            date: "2024-12-13".into(),
            msg_id: 2,
        },
        FileMeta {
            account: accounts.first().cloned().unwrap_or_else(|| "main".into()),
            channel: "demo-channel".into(),
            file_id: 1003,
            name: "doc-2024-12-14.pdf".into(),
            size: 2 * 1024 * 1024,
            mime: Some("application/pdf".into()),
            date: "2024-12-14".into(),
            msg_id: 3,
        },
        FileMeta {
            account: accounts.first().cloned().unwrap_or_else(|| "main".into()),
            channel: "demo-channel".into(),
            file_id: 1004,
            name: "photo-2024-11-01.jpg".into(),
            size: 5 * 1024 * 1024,
            mime: Some("image/jpeg".into()),
            date: "2024-11-01".into(),
            msg_id: 4,
        },
        FileMeta {
            account: accounts.first().cloned().unwrap_or_else(|| "main".into()),
            channel: "demo-channel".into(),
            file_id: 1005,
            name: "small-clip-2024-12-15.mp4".into(),
            size: 10 * 1024 * 1024,
            mime: Some("video/mp4".into()),
            date: "2024-12-15".into(),
            msg_id: 5,
        },
    ];

    let count = demo.len();
    for meta in &demo {
        store.upsert(meta)?;
    }

    tracing::info!("Seeded {} demo files into metadata store", count);
    Ok(())
}
