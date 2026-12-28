#[derive(PartialEq)]
pub enum State {
    Normal,
    Insert,
    Command(String),
}
