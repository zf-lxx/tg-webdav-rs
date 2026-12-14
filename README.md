# tg-webdav-rs

High-performance Telegram-backed virtual filesystem with WebDAV interface.

## Goals
- **Maximum download/streaming speed**: TDLib (official optimized client) via `tdlib-rs` — media-only DCs, parallel chunks, flood-wait handling.
- Virtual directories generated on-demand by rules (e.g. `channel/video/YYYY-MM-DD/filename`).
- Full WebDAV with correct Range requests for seeking and video playback.
- Streaming without full download.

## Architecture
- **Telegram**: TDLib → max speed.
- **Virtual FS**: Rule engine + metadata index, on-demand PROPFIND.
- **WebDAV**: `dav-server` custom `Filesystem` with streaming Range support.
- **Runtime**: Tokio, LTO release builds, optional cache.

## Status
Skeleton + CI/CD + Docker ready. Core TDLib client, VFS rules, and DavFileSystem still TODO (stubs in place).

## Quick start
```bash
export TG_API_ID=12345
export TG_API_HASH=yourhash
cargo run --release -- --listen 0.0.0.0:8080
```

Or Docker:
```bash
docker build -t tg-webdav-rs .
docker run -p 8080:8080 -e TG_API_ID=... -e TG_API_HASH=... -v ./data:/data tg-webdav-rs
```

## CI / Packaging
- `.github/workflows/ci.yml`
  - Build & test on push/PR
  - On tags `v*`: cross-platform release binaries
  - Docker image pushed to GHCR on main / tags

## Requirements
- Rust 1.80+
- Telegram API credentials from https://my.telegram.org
- `tdlib-rs` supplies prebuilt TDLib

## Roadmap
1. Real TDLib client + interactive/phone auth + session persist
2. Channel scanner + SQLite/Redis metadata
3. Configurable rule engine for virtual paths
4. Full `DavFileSystem` impl with Range streaming
5. Local range cache + concurrency limiter
6. Auth for WebDAV, health endpoints

License: MIT OR Apache-2.0
