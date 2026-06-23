//! Output format selection for the CLI (`--output json|table|csv`, `--raw-json`).
//!
//! The dispatch layer calls [`print_value`] with the selected [`OutputFormat`]
//! instead of always printing `{:?}`. This makes the CLI scriptable
//! (`--output json | jq …`) while keeping the readable Debug view as the default.

use serde::Serialize;
use std::cell::Cell;

/// How the CLI renders a successful result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum, Default)]
pub enum OutputFormat {
    /// Pretty-printed Rust Debug (`{:#?}`). The original default — readable
    /// for humans exploring the API interactively.
    #[default]
    Debug,
    /// Pretty-printed JSON (`serde_json::to_string_pretty`). Piped through
    /// `jq` or other JSON tooling.
    Json,
    /// Compact, single-line JSON (`serde_json::to_string`). Optimised for
    /// `jq`-friendly pipelines where whitespace doesn't matter.
    RawJson,
    /// Plain CSV via the `csv` crate. Best for spreadsheet import; one row
    /// per item in a list response, or a single row for a scalar response.
    Csv,
    /// Aligned table via `comfy-table`. A human-friendly alternative to Debug
    /// for list responses.
    Table,
}

thread_local! {
    /// The `--output` format selected on the command line, stashed once in
    /// `main` so the `print_result!` macro can read it from any call site
    /// without threading a parameter through every dispatch handler.
    static CURRENT_FORMAT: Cell<OutputFormat> = const { Cell::new(OutputFormat::Debug) };
}

/// Set the global output format. Called once from `main` after parsing the CLI.
pub fn set_format(format: OutputFormat) {
    CURRENT_FORMAT.with(|cell| cell.set(format));
}

/// Read the global output format (used by the `print_result!` macro).
pub fn current_format() -> OutputFormat {
    CURRENT_FORMAT.with(|cell| cell.get())
}

/// Render `value` to stdout according to `format`.
///
/// `value` must be `Serialize` (all SDK models are). Falls back to Debug if
/// serialization fails, printing a warning to stderr.
pub fn print_value<T: Serialize + std::fmt::Debug>(value: &T, format: OutputFormat) {
    match format {
        OutputFormat::Debug => println!("{value:#?}"),
        OutputFormat::Json => match serde_json::to_string_pretty(value) {
            Ok(s) => println!("{s}"),
            Err(e) => {
                eprintln!("warning: JSON serialization failed ({e}); falling back to Debug");
                println!("{value:#?}");
            }
        },
        OutputFormat::RawJson => match serde_json::to_string(value) {
            Ok(s) => println!("{s}"),
            Err(e) => {
                eprintln!("warning: JSON serialization failed ({e}); falling back to Debug");
                println!("{value:#?}");
            }
        },
        OutputFormat::Csv => print_csv(value),
        OutputFormat::Table => print_table(value),
    }
}

fn print_csv<T: Serialize + std::fmt::Debug>(value: &T) {
    let json = match serde_json::to_value(value) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("warning: CSV serialization failed ({e}); falling back to Debug");
            println!("{value:#?}");
            return;
        }
    };

    let mut wtr = csv::Writer::from_writer(std::io::stdout().lock());
    match &json {
        // A list → one CSV row per element.
        serde_json::Value::Array(items) => {
            for item in items {
                if let Err(e) = wtr.serialize(item) {
                    eprintln!("warning: CSV row serialization failed ({e})");
                }
            }
        }
        // A single object or scalar → one row.
        other => {
            if let Err(e) = wtr.serialize(other) {
                eprintln!("warning: CSV serialization failed ({e})");
            }
        }
    }
    let _ = wtr.flush();
}

fn print_table<T: Serialize + std::fmt::Debug>(value: &T) {
    use comfy_table::{Cell, ContentArrangement, Table};

    let json = match serde_json::to_value(value) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("warning: table rendering failed ({e}); falling back to Debug");
            println!("{value:#?}");
            return;
        }
    };

    let mut table = Table::new();
    table.set_content_arrangement(ContentArrangement::Dynamic);

    match &json {
        serde_json::Value::Array(items) if !items.is_empty() => {
            // Build headers from the first object's keys (stable order from serde_json).
            if let Some(first) = items.first().as_ref().and_then(|v| v.as_object()) {
                table.set_header(first.keys().map(Cell::new));
                for item in items {
                    if let Some(obj) = item.as_object() {
                        table.add_row(obj.values().map(|v| Cell::new(json_to_display(v))));
                    }
                }
            } else {
                // Array of scalars → single-column table.
                table.set_header(vec![Cell::new("value")]);
                for item in items {
                    table.add_row(vec![Cell::new(json_to_display(item))]);
                }
            }
        }
        serde_json::Value::Object(obj) => {
            table.set_header(vec![Cell::new("field"), Cell::new("value")]);
            for (k, v) in obj {
                table.add_row(vec![Cell::new(k), Cell::new(json_to_display(v))]);
            }
        }
        other => {
            table.set_header(vec![Cell::new("value")]);
            table.add_row(vec![Cell::new(json_to_display(other))]);
        }
    }

    println!("{table}");
}

fn json_to_display(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::Null => String::new(),
        serde_json::Value::Bool(b) => b.to_string(),
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}
