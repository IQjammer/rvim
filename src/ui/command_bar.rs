use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Flex, Layout, Rect},
    symbols::border,
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Widget},
};

use crate::{app::App, modes::state};

pub fn render_command_bar(area: Rect, buf: &mut Buffer, app: &App) -> Option<(u16, u16)> {
    let [area] = Layout::vertical([Constraint::Length(3)])
        .flex(Flex::Start)
        .areas(area);
    let [area] = Layout::horizontal([Constraint::Percentage(45)])
        .flex(Flex::Center)
        .areas(area);

    Clear.render(area, buf);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_set(border::THICK)
        .title_top(" Cmdline ")
        .title_alignment(Alignment::Center);
    let inner_area = block.inner(area);

    let line = if let state::State::Command(command) = &app.state {
        Line::from(vec![Span::raw("> "), Span::raw(command)])
    } else {
        Line::from(vec![Span::raw("> "), Span::raw("error")])
    };

    block.render(area, buf);

    let cursor: (u16, u16) = (
        (inner_area.x as usize + line.width()) as u16,
        (inner_area.y as usize) as u16,
    );

    line.render(inner_area, buf);

    Some(cursor)
}
