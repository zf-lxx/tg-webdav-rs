# tg-webdav-rs

High-performance Telegram-backed virtual filesystem with WebDAV interface.

**Features**: multi-account · multi-filters (type/size/date) · Range streaming · SQLite metadata · LRU range cache · auto-seed scanner · optional basic auth

## Goals
- Maximum download/streaming speed (TDLib media-DC + parallel).
- Virtual directories generated on-demand by rules + filters.
- Full WebDAV with correct Range requests for seeking and playback.
- Multi-account with independent sessions.

## Architecture
- **Telegram**: `AccountManager` holds per-account clients.
- **Virtual FS**: Account-rooted paths + filter segments (`type:`, `size:`, `date:`). Uses SQLite when populated.
- **Store**: SQLite (`metadata.db`) for channel/file metadata.
- **Scanner**: On startup seeds realistic demo data if the store is empty (ready for real TDLib history fetch).
- **Cache**: In-memory LRU for hot ranges (config `cache_size`).
- **WebDAV**: Custom `DavFileSystem` with Range support.
- **Runtime**: Tokio + hyper, LTO release builds.

## Status
Working end-to-end demo. Filters operate on seeded metadata. Real TDLib login + live channel scanning is the next step (tdlib-rs optional due to high RAM compile).

## Virtual directory filters
| Filter | Examples | Meaning |
|--------|----------|---------|
| `type:` | `type:video`, `type:document`, `type:photo`, `type:audio` | File type |
| `size:` | `size:>100MB`, `size:<50MB`, `size:10MB-500MB` | Size range |
| `date:` | `date:2024`, `date:2024-12`, `date:2024-12-14` | Publish date prefix |

Examples: `/main/type:video/size:>100MB/` · `/main/filters/`

## Quick start
```bash
cp config.example.toml config.toml
# edit accounts, paths (set metadata_db)
cargo run --release -- --config config.toml
```
On first run the scanner seeds demo files. Mount `http://127.0.0.1:8080` and use filters.

Single-account fallback:
```bash
export TG_API_ID=12345 TG_API_HASH=yourhash
cargo run --release -- --listen 0.0.0.0:8080
```

Docker:
```bash
docker build -t tg-webdav-rs .
docker run -p 8080:8080 \
  -v $(pwd)/config.toml:/config/config.toml \
  -v ./data:/data \
  tg-webdav-rs
```

## Config highlights
- `[[accounts]]` — multi-account
- `[auth]` — optional WebDAV basic auth
- `metadata_db` — SQLite path (scanner writes here)
- `cache_size` — LRU range cache entries
- `max_concurrent` — reserved for download pool

## CI / Packaging
`.github/workflows/ci.yml`: build/test on push/PR, release binaries + GHCR Docker on tags.

## Requirements
- Rust 1.80+
- Telegram API credentials from https://my.telegram.org
- Optional: enable `tdlib-rs` for native speed

## Roadmap
1. Real TDLib client + interactive auth + session persist (per account)
2. Live channel scanner using TDLib getChatHistory / searchMessages
3. More filters (duration, resolution, sender)
4. Concurrency limiter + disk range cache
5. Production hardening (metrics, graceful shutdown)

License: MIT OR Apache-2.0
