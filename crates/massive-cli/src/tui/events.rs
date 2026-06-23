//! Keyboard event → `Action` translation.
//!
//! Each screen's logic lives in the `App` struct (in `app.rs`); this module
//! just maps the key event to an action and lets the main loop apply it.

use crate::tui::app::{Action, App, Screen};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub fn handle_key(app: &mut App, key: KeyEvent) -> Action {
    // Global shortcuts first.
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        return Action::Quit;
    }
    if key.code == KeyCode::Char('q') {
        return Action::Quit;
    }

    match app.screen {
        Screen::AssetPicker => match key.code {
            KeyCode::Esc => Action::Quit,
            KeyCode::Down | KeyCode::Char('j') => Action::Move(1),
            KeyCode::Up | KeyCode::Char('k') => Action::Move(-1),
            KeyCode::Enter => Action::Confirm,
            _ => Action::None,
        },
        Screen::EndpointPicker => match key.code {
            KeyCode::Esc => Action::Back,
            KeyCode::Down | KeyCode::Char('j') => Action::Move(1),
            KeyCode::Up | KeyCode::Char('k') => Action::Move(-1),
            KeyCode::Enter => Action::Confirm,
            _ => Action::None,
        },
        Screen::ArgForm => match key.code {
            KeyCode::Esc => Action::Back,
            KeyCode::Enter => Action::Confirm,
            KeyCode::Tab | KeyCode::Down => Action::NextField,
            KeyCode::BackTab | KeyCode::Up => Action::PrevField,
            KeyCode::Backspace => Action::Backspace,
            KeyCode::Char(c) => Action::Char(c),
            _ => Action::None,
        },
        Screen::ResultView => match key.code {
            KeyCode::Esc | KeyCode::Enter => Action::Back,
            KeyCode::Up | KeyCode::Char('k') => Action::ScrollUp,
            KeyCode::Down | KeyCode::Char('j') => Action::ScrollDown,
            KeyCode::PageUp => Action::ScrollPageUp,
            KeyCode::PageDown => Action::ScrollPageDown,
            KeyCode::Home | KeyCode::Char('g') => Action::ScrollTop,
            KeyCode::End | KeyCode::Char('G') => Action::ScrollBottom,
            // 's' keeps going through the save path in mod.rs.
            KeyCode::Char('s') | KeyCode::Char('S') => Action::Char('s'),
            KeyCode::Char(_) => Action::Back,
            _ => Action::None,
        },
        Screen::Help => match key.code {
            KeyCode::Esc | KeyCode::Enter => Action::Back,
            _ => Action::None,
        },
    }
}
