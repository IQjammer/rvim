use crate::app::App;

pub fn up(app: &mut App) {
    app.cursor.1 = app.cursor.1.saturating_sub(1);
    update_x(app);
}

pub fn down(app: &mut App) {
    if app.cursor.1 < app.document.lines_len().saturating_sub(1) {
        app.cursor.1 = app.cursor.1.saturating_add(1);
        update_x(app);
    }
}

pub fn left(app: &mut App) {
    if app.cursor.0 >= 1 {
        app.cursor.0 = app.cursor.0.saturating_sub(1);
        app.wanted_cursor = app.cursor.0
    }
}

pub fn right(app: &mut App) {
    if app.cursor.0 < app.document.line_len(app.cursor.1) {
        app.cursor.0 += 1;
        app.wanted_cursor = app.cursor.0
    }
}

pub fn update_x(app: &mut App) {
    if app.wanted_cursor > app.document.line_len(app.cursor.1).saturating_sub(1) {
        app.cursor.0 = app.document.line_len(app.cursor.1).saturating_sub(1)
    } else {
        app.cursor.0 = app.wanted_cursor
    }
}

pub fn remove_char(app: &mut App) {
    if app.cursor.0 == 0 && app.cursor.1 != 0 {
        let local_wanted = app.document.line_len(app.cursor.1.saturating_sub(1));
        app.document.backspace(app.cursor);
        app.cursor.1 = app.cursor.1.saturating_sub(1);
        app.cursor.0 = local_wanted;
        app.wanted_cursor = app.cursor.0
    } else {
        app.document.backspace(app.cursor);
        app.cursor.0 = app.cursor.0.saturating_sub(1);
        app.wanted_cursor = app.cursor.0
    }
}
