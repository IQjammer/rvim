use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Flex, Layout, Rect},
    symbols::border,
    widgets::{Block, Borders, Clear, Paragraph, Widget},
};

use crate::app::App;

pub fn render_notification(area: Rect, buf: &mut Buffer, app: &App) -> Option<(u16, u16)> {
    let [area] = Layout::vertical([Constraint::Length(6)])
        .flex(Flex::Start)
        .areas(area);
    let [area] = Layout::horizontal([Constraint::Percentage(20)])
        .flex(Flex::End)
        .areas(area);

    Clear.render(area, buf);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_set(border::THICK)
        .title_top(" Notification ")
        .title_alignment(Alignment::Center);

    let inner_area = block.inner(area);

    block.render(area, buf);

    let notification = if app.status.is_err() {
        app.status.as_ref().err()?.to_string()
    } else {
        "none".to_string()
    };

    let notification_len = &notification.len();

    Paragraph::new(notification).render(inner_area, buf);

    let cursor: (u16, u16) = (
        (inner_area.x as usize + notification_len) as u16,
        (inner_area.y as usize) as u16,
    );

    Some(cursor)
}
