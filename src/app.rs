use std::{io, time::Duration};

use crate::document::Document;
use crate::modes::normal;
use crate::modes::state::State;
use crate::ui;
use crate::{action::Action, args};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{DefaultTerminal, Frame};

pub struct App {
    exit: bool,
    pub document: Document,
    pub path: String,
    pub cursor: (usize, usize),
    pub wcursor: usize,
    pub state: State,
}

impl App {
    pub fn new() -> Self {
        let path = args::parse().file;
        let document = Document::new(&path);
        let state = State::Normal;
        let cursor = (0, 0);
        let wcursor = 0;
        Self {
            exit: false,
            document,
            path,
            cursor,
            wcursor,
            state,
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
        if event::poll(Duration::from_millis(16))? {
            if let Event::Key(key) = event::read()?
                && key.kind == KeyEventKind::Press
            {
                let action = self.map_key_to_action(key);
                self.update(action);
            }
        } else {
            self.update(Action::Tick);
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
                _ => Action::Tick,
            }
        } else if self.state == State::Insert {
            match key.code {
                KeyCode::Esc => Action::Normal,
                _ => Action::Tick,
            }
        } else {
            todo!()
        }
    }

    fn update(&mut self, action: Action) {
        match action {
            Action::Quit => self.exit = true,
            Action::Down => normal::down(self),
            Action::Up => normal::up(self),
            Action::Left => normal::left(self),
            Action::Right => normal::right(self),
            Action::Insert => self.state = State::Insert,
            Action::Command => self.state = State::Command,
            Action::Normal => self.state = State::Normal,
            Action::Tick => {}
        }
    }
}
