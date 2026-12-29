pub mod command_bar;
pub mod editor;
pub mod notification;
use crate::app::App;
use ratatui::{buffer::Buffer, layout::Rect};

pub fn render(app: &App, area: Rect, buf: &mut Buffer) -> Option<(u16, u16)> {
    editor::render_editor(area, buf, app)
}
