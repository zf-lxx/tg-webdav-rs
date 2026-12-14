# tg-webdav-rs

High-performance Telegram-backed virtual filesystem with WebDAV interface. **Supports multiple accounts.**

## Goals
- **Maximum download/streaming speed**: TDLib (official optimized client) — media-only DCs, parallel chunks, flood-wait handling.
- Virtual directories generated on-demand by rules (e.g. `account/channel/video/YYYY-MM-DD/filename`).
- Full WebDAV with correct Range requests for seeking and video playback.
- Streaming without full download.
- Multi-account: each account has its own session and download pool.

## Architecture
- **Telegram**: Per-account TDLib clients managed by `AccountManager`.
- **Virtual FS**: Top-level dirs = account names, then rule-based subdirs.
- **WebDAV**: Full `DavFileSystem` + Range/seek. Downloads routed to the correct account.
- **Runtime**: Tokio + hyper, LTO release builds.

## Status
**Working multi-account demo**: Loads accounts from `config.toml` (or single env fallback). Root shows one folder per account. Range streaming works. Real TDLib auth + channel scanning still TODO.

## Quick start (multi-account)
1. Copy `config.example.toml` → `config.toml` and fill in your accounts.
2. Run:
```bash
cargo run --release -- --config config.toml
```
Then mount `http://127.0.0.1:8080` as WebDAV. You'll see account folders at the root.

### Single-account fallback
```bash
export TG_API_ID=12345
export TG_API_HASH=yourhash
cargo run --release -- --listen 0.0.0.0:8080
```

Or Docker (mount a config):
```bash
docker build -t tg-webdav-rs .
docker run -p 8080:8080 -v $(pwd)/config.toml:/app/config.toml -v ./data:/data tg-webdav-rs --config /app/config.toml
```

## CI / Packaging
- `.github/workflows/ci.yml`
  - Build & test on push/PR
  - On tags `v*`: cross-platform release binaries
  - Docker image pushed to GHCR on main / tags

## Requirements
- Rust 1.80+
- Telegram API credentials from https://my.telegram.org
- Optional: enable `tdlib-rs` for real high-speed downloads

## Roadmap
1. Wire real TDLib client + interactive/phone auth + session persist (per account)
2. Channel scanner + metadata store (SQLite)
3. Configurable rule engine for virtual paths
4. Local range cache + concurrency limiter for max speed
5. WebDAV auth, health endpoints, production hardening

License: MIT OR Apache-2.0
