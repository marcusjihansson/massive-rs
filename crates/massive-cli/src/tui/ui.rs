//! ratatui rendering for the TUI.
//!
//! One `render` function per screen; the main loop picks the right one
//! based on `app.screen`. We use `ratatui::text::Line`/`Span` for all
//! formatted output so the result pane can scroll the long SDK response.

use crate::tui::app::{App, Screen};
use crate::tui::spec::AssetId;
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Borders, List, ListItem, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState,
    Wrap,
};

pub fn render(f: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // title
            Constraint::Min(0),    // body
            Constraint::Length(3), // footer / message
        ])
        .split(f.area());

    render_title(f, chunks[0], app);
    match app.screen {
        Screen::AssetPicker => render_asset_picker(f, chunks[1], app),
        Screen::EndpointPicker => render_endpoint_picker(f, chunks[1], app),
        Screen::ArgForm => render_arg_form(f, chunks[1], app),
        Screen::ResultView => render_result(f, chunks[1], app),
        Screen::Help => render_help(f, chunks[1], app),
    }
    render_footer(f, chunks[2], app);
}

fn render_title(f: &mut Frame, area: Rect, app: &App) {
    let title = match app.screen {
        Screen::AssetPicker => "Massive — pick an asset",
        Screen::EndpointPicker => "Massive — pick an endpoint",
        Screen::ArgForm => "Massive — fill in the args",
        Screen::ResultView => "Massive — result",
        Screen::Help => "Massive — no TUI spec for this endpoint",
    };
    let block = Block::default()
        .borders(Borders::BOTTOM)
        .title(Span::styled(
            title,
            Style::default().add_modifier(Modifier::BOLD),
        ));
    f.render_widget(block, area);
}

fn render_asset_picker(f: &mut Frame, area: Rect, app: &App) {
    let count_for = |a: AssetId| app.specs.iter().filter(|s| s.asset == a).count();
    let items: Vec<ListItem> = AssetId::ALL
        .iter()
        .enumerate()
        .map(|(i, a)| {
            let marker = if i == app.focus { "▸ " } else { "  " };
            let count = count_for(*a);
            let line = Line::from(vec![
                Span::raw(marker),
                Span::styled(a.name(), Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(format!("  ({count} endpoints)")),
            ]);
            ListItem::new(line)
        })
        .collect();
    let list = List::new(items).block(Block::default().borders(Borders::NONE));
    f.render_widget(list, area);
}

fn render_endpoint_picker(f: &mut Frame, area: Rect, app: &App) {
    let endpoints = app.endpoints_for_selected();
    if endpoints.is_empty() {
        let p = Paragraph::new(format!(
            "No TUI spec registered for the {} asset yet.\n\nUse `massive {} <endpoint> --help` from the command line.",
            app.selected_asset.map(|a| a.name()).unwrap_or("?"),
            app.selected_asset.map(|a| a.name()).unwrap_or("?")
        ))
        .wrap(Wrap { trim: false });
        f.render_widget(p, area);
        return;
    }
    let items: Vec<ListItem> = endpoints
        .iter()
        .enumerate()
        .map(|(i, spec)| {
            let marker = if i == app.focus { "▸ " } else { "  " };
            let line = Line::from(vec![
                Span::raw(marker),
                Span::styled(spec.name, Style::default().add_modifier(Modifier::BOLD)),
                Span::raw("  "),
                Span::styled(spec.description, Style::default().fg(Color::DarkGray)),
            ]);
            ListItem::new(line)
        })
        .collect();
    let list = List::new(items).block(Block::default().borders(Borders::NONE));
    f.render_widget(list, area);
}

fn render_arg_form(f: &mut Frame, area: Rect, app: &App) {
    let Some(spec) = app.current_spec() else {
        return;
    };
    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(vec![
        Span::styled(spec.name, Style::default().add_modifier(Modifier::BOLD)),
        Span::raw("  "),
        Span::styled(spec.description, Style::default().fg(Color::DarkGray)),
    ]));
    lines.push(Line::from(""));

    for (i, arg) in spec.args.iter().enumerate() {
        let label_style = if i == app.arg_focus {
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        };
        let value = app.arg_inputs.get(i).map(String::as_str).unwrap_or("");
        let required = if arg.required { " *" } else { "" };
        let kind = match arg.kind {
            crate::tui::spec::ArgKind::Text => "text",
            crate::tui::spec::ArgKind::Number => "number",
            crate::tui::spec::ArgKind::Date => "YYYY-MM-DD",
            crate::tui::spec::ArgKind::Bool => "true/false",
            crate::tui::spec::ArgKind::TickerList => "AAPL,MSFT",
        };
        lines.push(Line::from(vec![
            Span::styled(format!("  {} ({kind}){required}: ", arg.label), label_style),
            Span::styled(
                if i == app.arg_focus {
                    format!("[{value}_]")
                } else {
                    value.to_string()
                },
                Style::default().fg(Color::Cyan),
            ),
        ]));
    }

    let p = Paragraph::new(lines).wrap(Wrap { trim: false });
    f.render_widget(p, area);
}

fn render_result(f: &mut Frame, area: Rect, app: &mut App) {
    let Some(result) = &app.last_result else {
        return;
    };

    let content_height = result.formatted.lines().count() as u16;
    let viewport_height = area.height;
    let max_scroll = content_height.saturating_sub(viewport_height);

    // Publish scroll geometry for the action handler. The handler
    // clamps to `result_max_scroll`; we also clamp here as a safety net.
    app.result_viewport_height = viewport_height;
    app.result_max_scroll = max_scroll;
    app.result_scroll = app.result_scroll.min(max_scroll);

    let p = Paragraph::new(result.formatted.as_str())
        .block(Block::default().borders(Borders::NONE))
        .wrap(Wrap { trim: false })
        .scroll((app.result_scroll, 0));
    f.render_widget(p, area);

    if max_scroll > 0 {
        let mut state = ScrollbarState::new(content_height as usize)
            .position(app.result_scroll as usize)
            .viewport_content_length(viewport_height as usize);
        f.render_stateful_widget(
            Scrollbar::default().orientation(ScrollbarOrientation::VerticalRight),
            area,
            &mut state,
        );
    }
}

fn render_help(f: &mut Frame, area: Rect, app: &App) {
    let asset = app.selected_asset.map(|a| a.name()).unwrap_or("?");
    let endpoint = app
        .selected_endpoint
        .and_then(|i| app.endpoints_for_selected().get(i).map(|s| s.name))
        .unwrap_or("?");
    let p = Paragraph::new(vec![
        Line::from(vec![Span::styled(
            "This endpoint has no TUI spec.",
            Style::default().add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from("Run it from your shell with:".to_string()),
        Line::from(""),
        Line::from(Span::styled(
            format!("  massive {asset} {endpoint} <args>"),
            Style::default().fg(Color::Cyan),
        )),
    ])
    .wrap(Wrap { trim: false });
    f.render_widget(p, area);
}

fn render_footer(f: &mut Frame, area: Rect, app: &App) {
    let text = if let Some(msg) = &app.message {
        Line::from(Span::styled(msg.clone(), Style::default().fg(Color::Green)))
    } else {
        let keys = match app.screen {
            Screen::AssetPicker => "↑↓ navigate · Enter select · q quit",
            Screen::EndpointPicker => "↑↓ navigate · Enter select · Esc back · q quit",
            Screen::ArgForm => "Tab next · Shift-Tab prev · Enter run · Esc back",
            Screen::ResultView => "↑↓/PgUp/PgDn scroll · Home/End jump · s save · any key back",
            Screen::Help => "Enter / Esc back · q quit",
        };
        Line::from(Span::styled(keys, Style::default().fg(Color::DarkGray)))
    };
    let p = Paragraph::new(text).block(Block::default().borders(Borders::TOP));
    f.render_widget(p, area);
}
