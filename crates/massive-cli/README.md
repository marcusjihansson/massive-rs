# massive-cli

[![Rust 1.85+](https://img.shields.io/badge/rust-1.85%2B-orange)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](../../LICENSE-MIT)

Command-line interface and interactive TUI for the [Massive.com](https://massive.com) REST API, built on top of [`massive-sdk`](../massive-sdk).

## Installation

```sh
cargo install --git https://github.com/marcusjihansson/massive-rs
```

Or build from a local clone:

```sh
cargo build --release -p massive-cli
```

## Usage

Set your API key via an environment variable:

```sh
export MASSIVE_API_KEY=your-key-here
```

Then run commands:

```sh
# Aggregate bars for AAPL
massive stocks aggregates AAPL 1 day 2025-01-01 2025-12-31

# Last quote
massive stocks last-quote AAPL

# Convert currency
massive forex convert EUR USD --amount 100
```

Launch the interactive TUI:

```sh
massive tui
```

## API key precedence

The CLI looks for a key in this order:

1. `--api-key YOUR_KEY` flag
2. `MASSIVE_API_KEY` environment variable
3. `~/.config/massive/api_key`
4. `~/.massive/api_key`

## Output formats

Most commands support `--output <json|table|csv|raw-json|debug>`.

## Shell completions

```sh
massive completions bash > /etc/bash_completion.d/massive
massive completions zsh > /usr/local/share/zsh/site-functions/_massive
massive completions fish > ~/.config/fish/completions/massive.fish
```

## Documentation

- [Workspace README](../../README.md)
- [massive-sdk docs](../massive-sdk)

## License

MIT. See [LICENSE-MIT](../../LICENSE-MIT).
