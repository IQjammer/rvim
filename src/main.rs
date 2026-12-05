mod action;
mod app;
mod args;
mod document;
mod modes;
mod ui;

use crate::app::App;
use std::io;

fn main() -> io::Result<()> {
    let mut terminal = ratatui::init();

    let mut app = App::new();
    let app_result = app.run(&mut terminal);

    ratatui::restore();
    app_result
}
