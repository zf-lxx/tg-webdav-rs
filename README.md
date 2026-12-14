# tg-webdav-rs

High-performance Telegram-backed virtual filesystem with WebDAV interface.

## Goals
- **Maximum download/streaming speed**: Use TDLib (official optimized client) via `tdlib-rs` for parallel media-DC downloads.
- Virtual directories generated on-demand by rules (e.g. `channel/video/YYYY-MM-DD/filename`).
- Full WebDAV support with Range requests for seeking and video playback.
- Streaming without requiring full download.

## Architecture
- **Telegram backend**: TDLib via `tdlib-rs` — best-in-class speed, native media DC support, parallel chunks, proper flood-wait handling.
- **Virtual FS**: Metadata indexer + rule engine. PROPFIND generates directory listings on demand.
- **WebDAV**: `dav-server` with custom `Filesystem` trait. Correct Range + streaming responses.
- **Performance**: Tokio async runtime, configurable concurrency pool, optional local disk/memory cache for hot ranges.

## Status
Initial skeleton. Next: TDLib client wiring + VFS rule engine.

## Requirements
- Rust 1.80+
- Telegram API ID & Hash from https://my.telegram.org
- `tdlib-rs` bundles prebuilt TDLib binaries

## Roadmap
1. TDLib client + session persistence
2. Channel message scanner / metadata store
3. Rule-based virtual directory engine
4. dav-server integration with Range streaming
5. Parallel download pool + cache
6. Config, Docker, auth

License: MIT OR Apache-2.0
