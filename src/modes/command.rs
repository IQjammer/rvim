use std::io;

use crate::app::App;

// pub fn read_command(app: &mut App, command: String) {
//     match command {
//         w => write(app),
//         _ => {}
//     }
// }

pub fn write(app: &mut App) -> Result<(), io::Error> {
    app.document.write(&app.path)
}
