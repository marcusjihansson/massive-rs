mod cli;
mod config;
mod dispatch;
mod output;
mod tui;

use crate::cli::{AssetCommands, Cli};
use crate::config::load_api_key;
use clap::Parser;
use massive_sdk::MassiveClient;
use massive_sdk::MassiveError;
use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    init_tracing(cli.verbose);

    let api_key = match load_api_key(cli.api_key.as_deref()) {
        Ok(k) => k,
        Err(e) => {
            eprintln!("error: no API key found. Provide one via:");
            eprintln!("  --api-key YOUR_KEY");
            eprintln!("  MASSIVE_API_KEY=YOUR_KEY (or in .env)");
            eprintln!("  ~/.config/massive/api_key (or ~/.massive/api_key)");
            return exit_code_for(&e);
        }
    };

    // No subcommand → TUI. Also allow explicit `massive tui`.
    if matches!(cli.command, AssetCommands::Tui) {
        return match tui::run(api_key).await {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("TUI error: {e}");
                ExitCode::from(2)
            }
        };
    }

    let mut builder = MassiveClient::builder(&api_key);
    if let Some(base_url) = cli.base_url.as_deref() {
        builder = builder.base_url(base_url);
    }
    let client = match builder.build() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: failed to build API client: {e}");
            return exit_code_for(&e);
        }
    };

    output::set_format(cli.output);
    let result = match cli.command {
        AssetCommands::Stocks(cmd) => dispatch::stocks::handle(&client, cmd).await,
        AssetCommands::Options(cmd) => dispatch::options::handle(&client, cmd).await,
        AssetCommands::Futures(cmd) => dispatch::futures::handle(&client, cmd).await,
        AssetCommands::Crypto(cmd) => dispatch::crypto::handle(&client, cmd).await,
        AssetCommands::Forex(cmd) => dispatch::forex::handle(&client, cmd).await,
        AssetCommands::Indices(cmd) => dispatch::indices::handle(&client, cmd).await,
        AssetCommands::Econ(cmd) => dispatch::economic::handle(&client, cmd).await,
        AssetCommands::Alt(cmd) => dispatch::alternative::handle(&client, cmd).await,
        AssetCommands::Partners(cmd) => dispatch::partners::handle(&client, cmd).await,
        AssetCommands::Completions { shell } => {
            use clap::CommandFactory;
            let mut cmd = Cli::command();
            let bin = "massive".to_string();
            clap_complete::generate(shell, &mut cmd, bin, &mut std::io::stdout());
            Ok(())
        }
        // Handled by the early-return above; reaching here is a logic error.
        AssetCommands::Tui => unreachable!("TUI is handled before the dispatch match"),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        // The error was already printed by `print_result!`; only set the code.
        Err(e) => exit_code_for(&e),
    }
}

/// Install a `tracing` subscriber driven by the `-v` flags and `RUST_LOG`.
///
/// - `0` (default): warnings only (unless `RUST_LOG` requests more).
/// - `1`: info, `2`: debug, `3+`: trace.
fn init_tracing(verbose: u8) {
    use tracing_subscriber::{EnvFilter, fmt, prelude::*};

    let level = match verbose {
        0 => "warn",
        1 => "info",
        2 => "debug",
        _ => "trace",
    };
    // `RUST_LOG` takes precedence when set; otherwise use the verbosity flag.
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(format!("massive_sdk={level}")));

    // Replace any existing subscriber; errors (e.g. already installed) are
    // non-fatal — logging is best-effort.
    let _ = tracing_subscriber::registry()
        .with(fmt::layer().with_target(false))
        .with(filter)
        .try_init();
}

/// Map an SDK error to a CLI exit code.
///
/// - `0` — success.
/// - `1` — user/config error (missing or rejected API key): the caller can fix
///   this without retrying.
/// - `2` — network, HTTP, rate-limit, or internal error: a transient or
///   server-side condition; retrying (possibly later) may succeed.
fn exit_code_for(err: &MassiveError) -> ExitCode {
    match err {
        MassiveError::MissingApiKey | MassiveError::Unauthorized => ExitCode::from(1),
        // Everything else (Http, Json, RateLimited, ApiError, Forbidden, Other)
        // is a network/server/internal condition → exit 2.
        _ => ExitCode::from(2),
    }
}
