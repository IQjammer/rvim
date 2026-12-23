pub enum Action {
    Up,
    Down,
    Left,
    Right,
    Insert,
    InsertChar(char),
    RemoveChar,
    Command,
    Normal,
    Quit,
    Tick,
}
