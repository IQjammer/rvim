use std::io;

use crate::document::Document;
use crate::modes;
use crate::modes::insert;
use crate::modes::normal;
use crate::modes::state::State;
use crate::ui;
use crate::{action::Action, args};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use crossterm::terminal;
use ratatui::{DefaultTerminal, Frame};

pub struct App {
    exit: bool,
    pub document: Document,
    pub path: String,
    pub cursor: (usize, usize),
    pub wanted_cursor: usize,
    term_size: (u16, u16),
    pub state: State,
    pub status: Result<(), io::Error>,
}

// every border is 1px thin.
// left + right = 2px (or top + bot)
const BORDER_SIZE: u16 = 2;

// in future it'll be changeble
const MARGIN_X: usize = 8; // letters before scroll
const MARGIN_Y: usize = 4; // lines before scroll

impl App {
    pub fn new() -> Self {
        let path = args::parse().file;
        let document = Document::new(&path);
        let state = State::Normal;
        let cursor = (0, 0);
        let wanted_cursor = 0;
        let term_size = terminal::size().unwrap();
        let status = Ok(());
        Self {
            exit: false,
            document,
            path,
            cursor,
            wanted_cursor,
            term_size,
            state,
            status,
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        let cursor = ui::render(self, frame.area(), frame.buffer_mut());
        Frame::set_cursor_position(frame, cursor.unwrap_or((0, 0)));
    }

    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            Event::Key(key) => {
                if key.kind == KeyEventKind::Press {
                    let action = self.map_key_to_action(key);
                    self.update(action);
                    self.update_scroll()
                }
            }
            Event::Resize(width, height) => {
                self.term_size.0 = width;
                self.term_size.1 = height;
                self.update_scroll()
            }
            _ => {}
        }

        Ok(())
    }

    fn map_key_to_action(&self, key: KeyEvent) -> Action {
        if self.state == State::Normal {
            match key.code {
                KeyCode::Char('q') => Action::Quit,
                KeyCode::Char('j') => Action::Down,
                KeyCode::Char('k') => Action::Up,
                KeyCode::Char('h') => Action::Left,
                KeyCode::Char('l') => Action::Right,
                KeyCode::Char('i') => Action::Insert,
                KeyCode::Char(':') => Action::Command,
                KeyCode::Char('x') => Action::RemoveChar,
                _ => Action::Tick,
            }
        } else if self.state == State::Insert {
            match key.code {
                KeyCode::Esc => Action::Normal,
                KeyCode::Char(c) => Action::InsertChar(c),
                KeyCode::Enter => Action::InsertChar('\n'),
                KeyCode::Down => Action::Down,
                KeyCode::Up => Action::Up,
                KeyCode::Left => Action::Left,
                KeyCode::Right => Action::Right,
                KeyCode::Backspace => Action::RemoveChar,
                _ => Action::Tick,
            }
        } else {
            match key.code {
                KeyCode::Esc => Action::Quit,
                KeyCode::Char(c) => Action::InsertChar(c),
                KeyCode::Enter => Action::SendCommand,
                _ => Action::Tick,
            }
        }
    }

    fn update_scroll(&mut self) {
        let view_width = self.term_size.0.saturating_sub(BORDER_SIZE) as usize;
        let mut scroll_x = self.document.scroll_offset.0;
        let cursor_x = self.cursor.0;

        let view_height = self.term_size.1.saturating_sub(BORDER_SIZE) as usize;
        let mut scroll_y = self.document.scroll_offset.1;
        let cursor_y = self.cursor.1;

        //horizontal scroll
        if cursor_x >= (scroll_x + view_width).saturating_sub(MARGIN_X) {
            scroll_x = cursor_x.saturating_sub(view_width.saturating_sub(MARGIN_X))
        } else if cursor_x.saturating_sub(MARGIN_X) < scroll_x {
            scroll_x = cursor_x.saturating_sub(MARGIN_X);
        }

        // vertical scroll
        if cursor_y >= (scroll_y + view_height).saturating_sub(MARGIN_Y) {
            scroll_y = (cursor_y.saturating_sub(view_height.saturating_sub(MARGIN_Y)))
                .min(self.document.lines_len().saturating_sub(view_height))
        } else if cursor_y.saturating_sub(MARGIN_Y) < scroll_y {
            scroll_y = cursor_y.saturating_sub(MARGIN_Y);
        }

        self.document.scroll_offset.0 = scroll_x;
        self.document.scroll_offset.1 = scroll_y;
    }

    fn update_cursor(&mut self) {
        // updating cursor_x
        if self.state != State::Insert
            && self.cursor.0 > self.document.line_len(self.cursor.1).saturating_sub(1)
        {
            self.cursor.0 = self.document.line_len(self.cursor.1).saturating_sub(1)
        }

        // updating cursor_y
        if self.cursor.1 > self.document.lines_len() {
            self.cursor.1 = self
                .cursor
                .1
                .saturating_sub(self.cursor.1 - self.document.lines_len().saturating_sub(1))
        }
    }

    fn execute_command(&mut self, command: String) -> Option<()> {
        match command.as_str() {
            "q" => self.exit = true,
            "w" => {
                let result = modes::command::write(self);

                if result.is_err() {
                    self.status = result
                }
            }
            "wq" => {
                let result = modes::command::write(self);

                if result.is_err() {
                    self.status = result
                } else {
                    self.exit = true
                }
            }
            _ => {}
        }
        Some(())
    }

    fn update(&mut self, action: Action) {
        if self.state == State::Normal {
            match action {
                Action::Quit => self.exit = true,
                Action::Down => normal::down(self),
                Action::Up => normal::up(self),
                Action::Left => normal::left(self),
                Action::Right => normal::right(self),
                Action::Insert => {
                    self.state = State::Insert;
                }
                Action::Command => self.state = State::Command(String::from("")),
                Action::RemoveChar => {
                    normal::remove_char(self);
                }
                _ => {}
            }
        } else if self.state == State::Insert {
            match action {
                Action::Quit => {
                    self.state = State::Normal;
                }
                Action::InsertChar(c) => {
                    self.document.typing(self.cursor, c);
                    if c != '\n' {
                        self.cursor.0 += 1;
                        self.wanted_cursor = self.cursor.0;
                    } else {
                        self.cursor.1 += 1;
                        self.cursor.0 = 0;
                        self.wanted_cursor = self.cursor.0;
                    }
                }
                Action::RemoveChar => {
                    insert::remove_char(self);
                }
                Action::Normal => self.state = State::Normal,
                Action::Down => insert::down(self),
                Action::Up => insert::up(self),
                Action::Left => insert::left(self),
                Action::Right => insert::right(self),
                _ => {}
            }
        } else {
            match action {
                Action::Quit => self.state = State::Normal,

                Action::InsertChar(c) => {
                    if let State::Command(buffer) = &mut self.state {
                        buffer.push(c);
                    }
                }

                Action::SendCommand => {
                    if let State::Command(buffer) = &mut self.state {
                        let command = buffer.to_string();
                        self.execute_command(command);
                    }
                    self.state = State::Normal
                }

                _ => {}
            }
        }
        self.update_cursor();
    }
}
