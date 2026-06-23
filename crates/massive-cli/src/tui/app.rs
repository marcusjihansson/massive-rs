//! The TUI's state machine. Owns the current screen, focused item, arg
//! inputs, and last result. Mutations happen through `Action`s returned
//! by `events::handle_key`.

use crate::tui::spec::{AssetId, TuiSpec};
use massive_sdk::error::MassiveError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Screen {
    AssetPicker,
    EndpointPicker,
    ArgForm,
    ResultView,
    Help,
}

#[derive(Debug)]
#[non_exhaustive]
pub enum Action {
    None,
    Quit,
    Back,
    /// Move the picker focus up or down by `delta` (typically +/- 1).
    Move(i32),
    /// Confirm the current selection (Enter on a picker or form).
    Confirm,
    /// Append `ch` to the current arg input.
    Char(char),
    /// Delete one character from the current arg input.
    Backspace,
    /// Tab forward to the next arg input (or wrap).
    NextField,
    /// Tab backward to the previous arg input.
    PrevField,
    /// Clear the status message at the bottom.
    /// Scaffolding for the non-blocking TUI error display (F6).
    #[allow(dead_code)]
    ClearMessage,
    /// Scroll the result view up by one line.
    ScrollUp,
    /// Scroll the result view down by one line.
    ScrollDown,
    /// Scroll the result view up by one page (viewport height).
    ScrollPageUp,
    /// Scroll the result view down by one page.
    ScrollPageDown,
    /// Jump the result view to the top.
    ScrollTop,
    /// Jump the result view to the bottom.
    ScrollBottom,
}

pub struct App {
    pub screen: Screen,
    pub focus: usize,
    pub selected_asset: Option<AssetId>,
    pub selected_endpoint: Option<usize>,
    pub arg_inputs: Vec<String>,
    pub arg_focus: usize,
    pub last_result: Option<ResultEntry>,
    pub message: Option<String>,
    /// Scaffolding for surfacing background-task errors in the non-blocking TUI (F6).
    #[allow(dead_code)]
    pub pending_error: Option<MassiveError>,
    pub should_quit: bool,
    pub specs: Vec<TuiSpec>,
    /// Vertical scroll offset (in lines) of the result Paragraph.
    pub result_scroll: u16,
    /// Max valid `result_scroll`, recomputed each render
    /// (= content_height.saturating_sub(viewport_height)).
    pub result_max_scroll: u16,
    /// Viewport height in lines, set by `render_result` each frame so
    /// the action handler can size PageUp/PageDown.
    pub result_viewport_height: u16,
}

impl Default for App {
    fn default() -> Self {
        Self {
            screen: Screen::AssetPicker,
            focus: 0,
            selected_asset: None,
            selected_endpoint: None,
            arg_inputs: Vec::new(),
            arg_focus: 0,
            last_result: None,
            message: None,
            pending_error: None,
            should_quit: false,
            specs: Vec::new(),
            result_scroll: 0,
            result_max_scroll: 0,
            result_viewport_height: 0,
        }
    }
}

#[derive(Debug)]
pub struct ResultEntry {
    pub asset: AssetId,
    pub endpoint_name: &'static str,
    pub formatted: String,
}

impl App {
    pub fn new() -> Self {
        Self {
            screen: Screen::AssetPicker,
            focus: 0,
            selected_asset: None,
            selected_endpoint: None,
            arg_inputs: Vec::new(),
            arg_focus: 0,
            last_result: None,
            message: None,
            pending_error: None,
            should_quit: false,
            specs: crate::tui::spec::registry(),
            result_scroll: 0,
            result_max_scroll: 0,
            result_viewport_height: 0,
        }
    }

    /// Specs available for the currently selected asset, filtered from
    /// the global registry.
    pub fn endpoints_for_selected(&self) -> Vec<&TuiSpec> {
        let Some(asset) = self.selected_asset else {
            return Vec::new();
        };
        self.specs.iter().filter(|s| s.asset == asset).collect()
    }

    pub fn current_spec(&self) -> Option<&TuiSpec> {
        let idx = self.selected_endpoint?;
        self.endpoints_for_selected().get(idx).copied()
    }

    /// Reset arg-form state when entering the ArgForm screen for a spec.
    pub fn reset_args_for(&mut self, spec: &TuiSpec) {
        self.arg_inputs = vec![String::new(); spec.args.len()];
        self.arg_focus = 0;
    }
}
