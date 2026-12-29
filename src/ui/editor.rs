use ratatui::{
    buffer::Buffer,
    layout::Rect,
    symbols::border,
    widgets::{Block, Paragraph, Widget},
};

use crate::app::App;
use crate::modes::state::State;
use crate::ui::{command_bar, notification};

pub fn render_editor(area: Rect, buf: &mut Buffer, app: &App) -> Option<(u16, u16)> {
    let block = Block::bordered()
        .border_set(border::THICK)
        .title_top(" Rvim ")
        .title_bottom(format!(" {} {}:{}", app.path, app.cursor.1, app.cursor.0));

    let inner_area = block.inner(area);
    let cursor = (
        (inner_area.x as usize + (app.cursor.0 - app.document.scroll_offset.0)) as u16,
        (inner_area.y as usize + (app.cursor.1 - app.document.scroll_offset.1)) as u16,
    );

    block.render(area, buf);
    Paragraph::new(app.document.get_text(inner_area.height, inner_area.width))
        .render(inner_area, buf);

    if app.status.is_err() {
        notification::render_notification(inner_area, buf, app);
    }

    if app.state != State::Insert && app.state != State::Normal {
        command_bar::render_command_bar(inner_area, buf, app)
    } else {
        Some(cursor)
    }
}
