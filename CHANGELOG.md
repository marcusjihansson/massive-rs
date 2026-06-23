# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Workspace split into `massive-sdk` (library) and `massive-cli` (binary/TUI)
- `MassiveClient::builder()` with configurable timeout, base URL, and retry
- Per-request timeout (default 30s, configurable via builder)
- Optional retry layer for HTTP 429 / 5xx behind the `retry` feature
- Dedicated error variants: `Forbidden` (403), `NotFound` (404), `BadRequest` (400)
- `#[non_exhaustive]` on `MassiveError` and public enums
- `MASSIVE_BASE_URL` env var + `--base-url` CLI flag
- `tracing` spans per request; `tracing-subscriber` init in the CLI
- `aggregates_all()` methods that follow `next_url` across all pages (stocks, options, crypto, forex, futures)
- `Pager::collect_max(max_pages)` for bounded pagination
- CLI `--output <json|table|csv|raw-json|debug>` format selection
- CLI `completions <shell>` subcommand (clap_complete)
- Non-blocking TUI: background task + channel + cancellation
- CLI exit codes (0 success, 1 user error, 2 network/server error)
- Domain newtypes (`Ticker`, `Timespan`, `Sort`, `AssetClass`, etc.) in `types` module
- `Query::add_opt_or()` helper (fixes duplicate `limit=` param bug)
- `ROADMAP.md` documenting the deferred WebSocket client
- MSRV 1.85, `rust-version` in manifests

### Fixed
- **Duplicate `limit=` query param** — `trades`/`quotes` and economy endpoints no longer emit two `limit=` params, which silently defeated the caller's limit
- **API key leak via `Debug`** — `MassiveClient` now redacts `api_key` in `{:?}` output
- **Indices `previous_day`** — now includes `adjusted=true` for consistency with other asset classes
- **`ApiError.body` unbounded** — error bodies are now truncated to 4 KiB at construction

## [0.1.0] - 2024-01-01

Initial release covering 130 endpoints across stocks, options, futures, crypto, forex, indices, economy, alternative data, and partners.
