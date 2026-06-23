//! Save the current TUI result to a `.txt` file on disk.
//!
//! File I/O happens via `tokio::fs` so it never blocks the async event loop
//! (F11 — previously this used `std::fs::write`, which is a blocking call on
//! the async path).

use crate::tui::app::ResultEntry;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub async fn save_result(result: &ResultEntry) -> std::io::Result<PathBuf> {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let path = PathBuf::from(format!(
        "massive_result_{}_{}_{ts}.txt",
        result.asset.name(),
        result.endpoint_name
    ));
    // `tokio::fs::write` runs the write on the runtime, keeping the event
    // loop responsive. `as_bytes().to_vec()` gives a `Vec<u8>` which the
    // async write accepts unambiguously.
    tokio::fs::write(&path, result.formatted.as_bytes().to_vec()).await?;
    Ok(path)
}
