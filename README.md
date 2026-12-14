# tg-webdav-rs

High-performance Telegram-backed virtual filesystem with WebDAV interface. **Supports multiple accounts + multi-filters.**

## Goals
- **Maximum download/streaming speed**: TDLib (official optimized client) — media-only DCs, parallel chunks, flood-wait handling.
- Virtual directories generated on-demand by rules + filters (type / size / date).
- Full WebDAV with correct Range requests for seeking and video playback.
- Streaming without full download.
- Multi-account: each account has its own session and download pool.

## Architecture
- **Telegram**: Per-account TDLib clients managed by `AccountManager`.
- **Virtual FS**: Top-level = accounts. Path segments can be filters (`type:video`, `size:>100MB`, `date:2024-12`).
- **WebDAV**: Full `DavFileSystem` + Range/seek. Downloads routed to the correct account.
- **Runtime**: Tokio + hyper, LTO release builds.

## Status
**Working multi-account + multi-filter demo**. Real TDLib auth + channel scanning still TODO.

## Virtual directory filters
You can append filter segments anywhere in the path:

| Filter | Examples | Meaning |
|--------|----------|---------|
| `type:` | `type:video`, `type:document`, `type:photo`, `type:audio` | File type |
| `size:` | `size:>100MB`, `size:<50MB`, `size:10MB-500MB` | Size range |
| `date:` | `date:2024`, `date:2024-12`, `date:2024-12-14` | Date prefix (publish time) |

**Examples**:
- `/main/type:video/size:>100MB/`
- `/main/channels/demo/date:2024-12/type:video/`
- `/main/filters/` (shows available filter shortcuts)

## Quick start (multi-account)
1. Copy `config.example.toml` → `config.toml` and fill in your accounts.
2. Run:
```bash
cargo run --release -- --config config.toml
```
Then mount `http://127.0.0.1:8080` as WebDAV. Root shows account folders; navigate with filters.

### Single-account fallback
```bash
export TG_API_ID=12345
export TG_API_HASH=yourhash
cargo run --release -- --listen 0.0.0.0:8080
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
2. Channel scanner + metadata store (SQLite) so filters hit real data
3. More filters (duration, resolution, sender, etc.)
4. Local range cache + concurrency limiter for max speed
5. WebDAV auth, health endpoints, production hardening

License: MIT OR Apache-2.0
