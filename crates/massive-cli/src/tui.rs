//! The interactive TUI. Launches with `massive` (no args) or `massive tui`.
//!
//! Flow:
//! 1. `run(api_key)` constructs a `MassiveClient` and an `App`
//! 2. We hand control to `ratatui` which calls our `render` and
//!    `handle_key` callbacks in a loop
//! 3. When the user Confirms an arg form, we run the spec's `run` closure
//!    in a background task and push the result back into the app state
//! 4. On the Result screen, `s` saves the formatted text to a `.txt`
//!    file; any other key goes back to the EndpointPicker

pub mod app;
pub mod events;
pub mod macros;
pub mod output;
pub mod save;
pub mod spec;
pub mod specs;
pub mod ui;

use crate::tui::app::{Action, App, ResultEntry, Screen};
use crate::tui::output::{format_error, format_value};
use crate::tui::spec::AssetId;
use crate::tui::spec::TuiSpec;
use crossterm::event::{self, Event, KeyEvent};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use massive_sdk::client::MassiveClient;
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use std::io;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Launch the TUI. `api_key` is the Massive API key.
pub async fn run(api_key: String) -> Result<(), Box<dyn std::error::Error>> {
    // Hold the client in an `Arc` so each spec call gets its own clone.
    // No `Box::leak`, no `'static` references — the `Arc` is dropped
    // when `run` returns at the end of the TUI session.
    let client = Arc::new(MassiveClient::new(api_key));

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // `App::new()` already populates `specs` via the spec registry, so we do
    // not reassign it here (F27 — the previous reassign rebuilt the registry
    // for no reason).
    let mut app = App::new();

    let result = event_loop(&mut terminal, &client, &mut app).await;

    disable_raw_mode().ok();
    execute!(terminal.backend_mut(), LeaveAlternateScreen).ok();
    terminal.show_cursor().ok();

    result
}

async fn event_loop<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    client: &Arc<MassiveClient>,
    app: &mut App,
) -> Result<(), Box<dyn std::error::Error>> {
    let tick = Duration::from_millis(100);
    let mut last_message_clear = Instant::now();

    loop {
        terminal.draw(|f| ui::render(f, &mut *app))?;

        if event::poll(tick)? {
            match event::read()? {
                Event::Key(key) => apply_action(terminal, client, app, key).await,
                // Explicitly handle terminal resizes: clear the screen so the
                // next draw reflows cleanly into the new dimensions (F32).
                Event::Resize(_, _) => {
                    let _ = terminal.clear();
                }
                // Mouse and other events are ignored for now.
                _ => {}
            }
        }

        if app.should_quit {
            return Ok(());
        }

        if last_message_clear.elapsed() > Duration::from_secs(3) {
            app.message = None;
            last_message_clear = Instant::now();
        }
    }
}

async fn apply_action<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    client: &Arc<MassiveClient>,
    app: &mut App,
    key: KeyEvent,
) {
    let action = events::handle_key(app, key);

    match action {
        Action::None => {}
        Action::Quit => {
            app.should_quit = true;
        }
        Action::Back => {
            app.screen = match app.screen {
                Screen::AssetPicker => {
                    app.should_quit = true;
                    Screen::AssetPicker
                }
                Screen::EndpointPicker => Screen::AssetPicker,
                Screen::ArgForm => Screen::EndpointPicker,
                Screen::ResultView | Screen::Help => Screen::EndpointPicker,
            };
        }
        Action::Move(delta) => {
            let max = match app.screen {
                Screen::AssetPicker => AssetId::ALL.len(),
                Screen::EndpointPicker => app.endpoints_for_selected().len(),
                _ => 0,
            };
            if max > 0 {
                let new = (app.focus as i32 + delta).rem_euclid(max as i32) as usize;
                app.focus = new;
            }
        }
        Action::Confirm => match app.screen {
            Screen::AssetPicker => {
                app.selected_asset = AssetId::ALL.get(app.focus).copied();
                app.selected_endpoint = None;
                app.focus = 0;
                if app.endpoints_for_selected().is_empty() {
                    app.screen = Screen::Help;
                } else {
                    app.screen = Screen::EndpointPicker;
                }
            }
            Screen::EndpointPicker => {
                app.selected_endpoint = Some(app.focus);
                let spec = app
                    .endpoints_for_selected()
                    .get(app.focus)
                    .copied()
                    .cloned();
                if let Some(spec) = spec {
                    app.reset_args_for(&spec);
                    if spec.args.is_empty() {
                        run_spec_background(terminal, client, app, &spec).await;
                    } else {
                        app.screen = Screen::ArgForm;
                    }
                }
            }
            Screen::ArgForm => {
                let spec = app
                    .endpoints_for_selected()
                    .get(app.selected_endpoint.unwrap_or(0))
                    .copied()
                    .cloned();
                if let Some(spec) = spec {
                    if validate_args(app, &spec) {
                        run_spec_background(terminal, client, app, &spec).await;
                    } else {
                        app.message = Some("Missing required args".into());
                    }
                }
            }
            Screen::ResultView | Screen::Help => {
                app.screen = Screen::EndpointPicker;
            }
        },
        Action::Char(c) => {
            if app.screen == Screen::ArgForm {
                if let Some(s) = app.arg_inputs.get_mut(app.arg_focus) {
                    s.push(c);
                }
            } else if app.screen == Screen::ResultView && (c == 's' || c == 'S') {
                if let Some(result) = &app.last_result {
                    match save::save_result(result).await {
                        Ok(path) => app.message = Some(format!("Saved to {}", path.display())),
                        Err(e) => app.message = Some(format!("Save failed: {e}")),
                    }
                }
            }
        }
        Action::Backspace => {
            if app.screen == Screen::ArgForm {
                if let Some(s) = app.arg_inputs.get_mut(app.arg_focus) {
                    s.pop();
                }
            }
        }
        Action::NextField => {
            if let Some(spec) = app.current_spec() {
                if !spec.args.is_empty() {
                    app.arg_focus = (app.arg_focus + 1) % spec.args.len();
                }
            }
        }
        Action::PrevField => {
            if let Some(spec) = app.current_spec() {
                if !spec.args.is_empty() {
                    app.arg_focus = (app.arg_focus + spec.args.len() - 1) % spec.args.len();
                }
            }
        }
        Action::ClearMessage => {
            app.message = None;
        }
        Action::ScrollUp => {
            if app.screen == Screen::ResultView {
                app.result_scroll = app.result_scroll.saturating_sub(1);
            }
        }
        Action::ScrollDown => {
            if app.screen == Screen::ResultView {
                let next = app.result_scroll.saturating_add(1);
                app.result_scroll = next.min(app.result_max_scroll);
            }
        }
        Action::ScrollPageUp => {
            if app.screen == Screen::ResultView {
                let page = app.result_viewport_height.max(1);
                app.result_scroll = app.result_scroll.saturating_sub(page);
            }
        }
        Action::ScrollPageDown => {
            if app.screen == Screen::ResultView {
                let page = app.result_viewport_height.max(1);
                let next = app.result_scroll.saturating_add(page);
                app.result_scroll = next.min(app.result_max_scroll);
            }
        }
        Action::ScrollTop => {
            if app.screen == Screen::ResultView {
                app.result_scroll = 0;
            }
        }
        Action::ScrollBottom => {
            if app.screen == Screen::ResultView {
                app.result_scroll = app.result_max_scroll;
            }
        }
    }
}

fn validate_args(app: &App, spec: &TuiSpec) -> bool {
    spec.args.iter().enumerate().all(|(i, arg)| {
        if arg.required {
            app.arg_inputs
                .get(i)
                .map(|s| !s.is_empty())
                .unwrap_or(false)
        } else {
            true
        }
    })
}

/// The message a background spec task sends back to the event loop.
struct SpecOutcome {
    asset: crate::tui::spec::AssetId,
    endpoint_name: &'static str,
    result: Result<Box<dyn std::any::Any + Send>, massive_sdk::MassiveError>,
}

/// Spawn a spec run on a background task and return a channel + `JoinHandle`.
///
/// The event loop polls the channel each tick; when a message arrives it
/// updates the app state. The `JoinHandle` lets the loop cancel the task
/// (abort) if the user navigates away before completion.
fn spawn_spec(
    client: &Arc<MassiveClient>,
    spec: &TuiSpec,
    args: Vec<String>,
) -> (
    tokio::sync::mpsc::Receiver<SpecOutcome>,
    tokio::task::JoinHandle<()>,
) {
    let (tx, rx) = tokio::sync::mpsc::channel::<SpecOutcome>(1);
    let client = client.clone();
    let run = spec.run;
    let asset = spec.asset;
    let name = spec.name;
    let handle = tokio::spawn(async move {
        let outcome = run(client, args).await;
        // `send` may fail if the receiver was dropped (user navigated away);
        // that's fine — the result is simply discarded.
        let _ = tx
            .send(SpecOutcome {
                asset,
                endpoint_name: name,
                result: outcome,
            })
            .await;
    });
    (rx, handle)
}

async fn run_spec_background<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    client: &Arc<MassiveClient>,
    app: &mut App,
    spec: &TuiSpec,
) {
    let args = app.arg_inputs.clone();

    // Show "running…" so the user gets feedback immediately, not after the
    // network call finishes. The event loop stays responsive while the task
    // runs — the user can cancel with Esc/Back (F6 non-blocking TUI).
    let _ = terminal.draw(|f| {
        app.message = Some("Running… (Esc to cancel)".into());
        ui::render(f, &mut *app);
    });

    let (mut rx, handle) = spawn_spec(client, spec, args);

    // Poll the channel while also allowing the user to cancel.
    loop {
        // Check for user cancellation (Esc/Back).
        if event::poll(std::time::Duration::ZERO).unwrap_or(false) {
            if let Ok(Event::Key(key)) = event::read() {
                let action = events::handle_key(app, key);
                if matches!(action, Action::Back) || matches!(action, Action::Quit) {
                    // Cancel the background task and return to the previous screen.
                    handle.abort();
                    app.message = Some("Cancelled".into());
                    app.screen = Screen::EndpointPicker;
                    return;
                }
            }
        }

        // Non-blocking check for the result.
        match rx.try_recv() {
            Ok(outcome) => {
                apply_spec_outcome(app, outcome);
                let _ = terminal.draw(|f| ui::render(f, &mut *app));
                return;
            }
            Err(tokio::sync::mpsc::error::TryRecvError::Empty) => {
                // Still running — redraw the "Running…" state and yield.
                let _ = terminal.draw(|f| {
                    ui::render(f, &mut *app);
                });
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            }
            Err(tokio::sync::mpsc::error::TryRecvError::Disconnected) => {
                // Task was cancelled or panicked.
                app.message = Some("Request cancelled or failed".into());
                app.screen = Screen::EndpointPicker;
                let _ = terminal.draw(|f| ui::render(f, &mut *app));
                return;
            }
        }
    }
}

/// Apply a completed spec outcome to the app state.
fn apply_spec_outcome(app: &mut App, outcome: SpecOutcome) {
    match outcome.result {
        Ok(value) => {
            let formatted = format_value(value.as_ref());
            app.last_result = Some(ResultEntry {
                asset: outcome.asset,
                endpoint_name: outcome.endpoint_name,
                formatted,
            });
            app.result_scroll = 0;
            app.screen = Screen::ResultView;
            app.message = Some("Done. Press any key to go back, 's' to save.".to_string());
        }
        Err(e) => {
            app.message = Some(format!("Error: {e}"));
            app.screen = Screen::ResultView;
            app.last_result = Some(ResultEntry {
                asset: outcome.asset,
                endpoint_name: outcome.endpoint_name,
                formatted: format_error(&e),
            });
            app.result_scroll = 0;
        }
    }
}

#[cfg(test)]
mod smoke_tests {
    use super::app::{App, Screen};
    use super::ui::render;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    #[test]
    fn renders_asset_picker_without_panic() {
        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        let mut app = App::new();
        app.screen = Screen::AssetPicker;

        terminal.draw(|f| render(f, &mut app)).unwrap();

        let buffer = terminal.backend().buffer();
        let text: String = buffer
            .content()
            .iter()
            .map(|cell| cell.symbol().to_string())
            .collect();
        assert!(
            text.contains("Stocks") || text.contains("stocks"),
            "asset picker should list assets"
        );
    }

    #[test]
    fn renders_endpoint_picker_without_panic() {
        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        let mut app = App::new();
        app.screen = Screen::EndpointPicker;
        app.selected_asset = app.specs.first().map(|s| s.asset);

        terminal.draw(|f| render(f, &mut app)).unwrap();
    }

    #[test]
    fn renders_arg_form_without_panic() {
        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        let mut app = App::new();
        app.screen = Screen::ArgForm;
        app.selected_asset = app.specs.first().map(|s| s.asset);
        app.selected_endpoint = Some(0);
        let spec = app.endpoints_for_selected().into_iter().next().cloned();
        if let Some(spec) = spec {
            app.reset_args_for(&spec);
        }

        terminal.draw(|f| render(f, &mut app)).unwrap();
    }

    #[test]
    fn renders_result_view_without_panic() {
        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        let mut app = App::new();
        app.screen = Screen::ResultView;
        app.message = Some("Done.".to_string());

        terminal.draw(|f| render(f, &mut app)).unwrap();
    }

    #[test]
    fn renders_help_without_panic() {
        let backend = TestBackend::new(80, 24);
        let mut terminal = Terminal::new(backend).unwrap();
        let mut app = App::new();
        app.screen = Screen::Help;

        terminal.draw(|f| render(f, &mut app)).unwrap();
    }
}
