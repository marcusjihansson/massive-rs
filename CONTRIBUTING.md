# Contributing

Thanks for your interest in contributing to `massive-rs`! This guide covers the
basics of getting set up, running tests, and the project conventions.

## Getting started

```sh
# Clone and build the workspace
git clone https://github.com/marcusjihansson/massive-rs
cd massive-rs
cargo build --workspace

# Run the full test suite (uses wiremock — no real API key needed)
cargo test --workspace

# Lint
cargo clippy --workspace --all-targets --all-features -- -D warnings

# Build docs
cargo doc --workspace --no-deps --all-features
```

### API key setup (for live testing)

The test suite uses `wiremock` and does **not** require a real API key. To test
against the live API, set your key:

```sh
export MASSIVE_API_KEY=your-key-here
```

Or place it in `~/.config/massive/api_key`.

## Project structure

```
massive-rs/                      workspace root
├── crates/
│   ├── massive-sdk/             library (no CLI/TUI deps)
│   └── massive-cli/             binary: CLI + TUI (depends on massive-sdk)
├── Cargo.toml                   workspace manifest
├── Cargo.lock                   committed (binaries present)
├── README.md, CHANGELOG.md, ROADMAP.md
├── LICENSE-MIT
└── .github/                     CI, Dependabot, issue templates
```

### Key conventions

- **Feature flags** — asset classes are behind feature flags in the SDK; the
  CLI enables all of them by default (`full-sdk`).
- **`#[non_exhaustive]`** — public enums and error variants are
  `#[non_exhaustive]`; adding variants in a minor release is not a breaking
  change.
- **Error bodies** — `ApiError.body` is truncated to 4 KiB at construction to
  prevent unbounded memory growth.
- **API key redaction** — `MassiveClient` never exposes the key via `Debug`.

## Pull request workflow

1. Fork and create a feature branch from `main`.
2. Run `cargo fmt`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`,
   and `cargo test --workspace` before submitting.
3. Add a `CHANGELOG.md` entry under `[Unreleased]`.
4. Open a PR describing the change and referencing any relevant issue.

## MSRV

The minimum supported Rust version is **1.85** (edition 2024). CI tests against
this version; avoid features that require a newer toolchain.

## License

Licensed under MIT. Contributions are accepted under the same terms.
