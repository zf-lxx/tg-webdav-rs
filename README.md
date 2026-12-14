# tg-webdav-rs

High-performance Telegram-backed virtual filesystem with WebDAV interface.

## Goals
- **Maximum download/streaming speed**: TDLib (official optimized client) — media-only DCs, parallel chunks, flood-wait handling.
- Virtual directories generated on-demand by rules (e.g. `channel/video/YYYY-MM-DD/filename`).
- Full WebDAV with correct Range requests for seeking and video playback.
- Streaming without full download.

## Architecture
- **Telegram**: TDLib interface (stub currently; enable real client for production speed).
- **Virtual FS**: Rule-based on-demand directory generation (demo structure included).
- **WebDAV**: Full `DavFileSystem` implementation with Range/seek support for streaming.
- **Runtime**: Tokio + hyper, LTO release builds.

## Status
**Working demo**: Starts a real WebDAV server with virtual directories (`demo-channel/video/YYYY-MM-DD/...`) and Range-capable file reads. Compiles and runs. Real TDLib auth + channel scanning is the next major piece (tdlib-rs is optional because generated code needs high RAM to compile).

## Quick start
```bash
export TG_API_ID=12345
export TG_API_HASH=yourhash
cargo run --release -- --listen 0.0.0.0:8080
```
Then mount: `http://127.0.0.1:8080` as WebDAV (any client: rclone, Cyberduck, Finder, Infuse, etc.).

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
- Telegram API credentials from https://my.telegram.org (for real mode)
- Optional: enable `tdlib-rs` feature + high-memory build for native TDLib speed

## Roadmap
1. Wire real TDLib client + interactive/phone auth + session persist
2. Channel scanner + metadata store (SQLite)
3. Configurable rule engine for virtual paths
4. Local range cache + concurrency limiter for max speed
5. WebDAV auth, health endpoints, production hardening

License: MIT OR Apache-2.0
