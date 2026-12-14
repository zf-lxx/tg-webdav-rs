# tg-webdav-rs

High-performance Telegram-backed virtual filesystem with WebDAV interface.

**Features**: multi-account · multi-filters (type/size/date) · Range streaming · SQLite metadata · LRU range cache · auto-seed scanner · auth state machine · optional TDLib · concurrency limiter

## Goals
- Maximum download/streaming speed (TDLib media-DC + parallel).
- Virtual directories generated on-demand by rules + filters.
- Full WebDAV with correct Range requests for seeking and playback.
- Multi-account with independent sessions.

## Architecture
- **Telegram**: `AccountManager` holds per-account clients. Real TDLib is behind feature flags.
- **Auth**: `AuthMachine` drives WaitTdlibParameters → WaitPhoneNumber → WaitCode → WaitPassword → Ready.
- **Virtual FS**: Account-rooted paths + filter segments (`type:`, `size:`, `date:`). Uses SQLite when populated.
- **Store**: SQLite (`metadata.db`) for channel/file metadata.
- **Scanner**: On startup seeds realistic demo data if the store is empty (interface ready for TDLib getChatHistory).
- **Cache**: In-memory LRU for hot ranges (config `cache_size`).
- **Limiter**: Per-account Semaphore controlling concurrent downloads (`max_concurrent`).
- **WebDAV**: Custom `DavFileSystem` with Range support.
- **Runtime**: Tokio + hyper, LTO release builds.

## Status
Working end-to-end demo. Real TDLib auth calls are wired behind feature flags. Live channel scan and media-DC parallel download still need completion.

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

### Real TDLib (optional)

**Recommended** — use a pre-installed `libtdjson` (avoids compiling TDLib from source):

```bash
# Install TDLib system-wide (example for Ubuntu/Debian)
# Or set LOCAL_TDLIB_PATH to a prebuilt TDLib directory containing lib/ and include/

# Option A: pkg-config
cargo run --release --features tdlib-pkgconfig -- --config config.toml

# Option B: local path
export LOCAL_TDLIB_PATH=/path/to/tdlib
cargo run --release --features tdlib-local -- --config config.toml
```

**Not recommended on low-memory machines** — download & build TDLib (needs ~4GB+ RAM):
```bash
cargo run --release --features tdlib -- --config config.toml
```

Sessions persist under each account's `db_dir`. Auth machine is ready to drive interactive login.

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
- `max_concurrent` — max parallel downloads per account

## CI / Packaging
`.github/workflows/ci.yml`: build/test on push/PR, release binaries + GHCR Docker on tags.

## Requirements
- Rust 1.80+
- Telegram API credentials from https://my.telegram.org
- Optional: system `libtdjson` + `--features tdlib-pkgconfig` or `tdlib-local` for native speed

## Roadmap
1. Complete live channel scanner (getChatHistory / searchMessages)
2. Real parallel range download from media DCs
3. More filters (duration, resolution, sender)
4. Disk range cache + production hardening

License: MIT OR Apache-2.0
