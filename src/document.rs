use ratatui::text::Line;
use ropey::Rope;
use std::fs::File;
use std::io::{self, Write};
use std::io::{BufReader, BufWriter};

pub struct Document {
    rope: Rope,
    pub scroll_offset: (usize, usize),
}

impl Document {
    pub fn new(path: &str) -> Self {
        let rope = Document::parse_file(path).unwrap();
        Self {
            rope,
            scroll_offset: (0, 0),
        }
    }

    fn parse_file(path: &str) -> Option<Rope> {
        Rope::from_reader(BufReader::new(File::open(path).ok()?)).ok()
    }

    pub fn get_text(&self, height: u16, width: u16) -> Vec<Line<'static>> {
        let total_lines = self.lines_len();
        let width = width as usize;

        let start = self.scroll_offset.1.min(total_lines);
        let end = (start + height as usize).min(total_lines);

        (start..end)
            .map(|line_idx| {
                let line_slice = self.rope.line(line_idx);

                let scroll_x = self.scroll_offset.0;
                let visible_len = self.line_len(line_idx);

                let trimmed = line_slice
                    .slice(scroll_x.min(visible_len)..(width + scroll_x).min(visible_len))
                    .to_string();

                Line::from(trimmed)
            })
            .collect()
    }

    pub fn remove_char(&mut self, cursor: (usize, usize)) {
        let idx = self.rope.line_to_char(cursor.1) + cursor.0;

        let stripped_len = self.line_len(cursor.1);

        if cursor.0 < stripped_len {
            self.rope.remove(idx..idx + 1);
        }
    }

    pub fn backspace(&mut self, cursor: (usize, usize)) {
        let idx = self.rope.line_to_char(cursor.1) + cursor.0;
        let line = self.rope.line(cursor.1.saturating_sub(1));

        let prev_stripped_len = self.line_len(cursor.1.saturating_sub(1));
        let diff = (line.len_chars()) - prev_stripped_len;

        let stripped_len = self.line_len(cursor.1) + 1;

        if cursor.0 == 0 && cursor.0 < prev_stripped_len {
            self.rope.remove(idx.saturating_sub(diff)..idx);
        } else if cursor.0 != 0 && cursor.0 < stripped_len {
            self.rope.remove(idx.saturating_sub(1)..idx);
        }
    }

    pub fn write(&self, path: &String) -> Result<(), io::Error> {
        let mut save = BufWriter::new(File::create(path)?);
        self.rope.write_to(&mut save)?;
        save.flush()
    }

    pub fn typing(&mut self, cursor: (usize, usize), char: char) {
        let idx = self.rope.line_to_char(cursor.1) + cursor.0;

        self.rope.insert_char(idx, char);
    }

    pub fn lines_len(&self) -> usize {
        let mut len = self.rope.len_lines();

        if len > 1 && self.rope.line(len.saturating_sub(1)).len_chars() < 1 {
            len -= 1;
        }

        len
    }

    pub fn line_len(&self, idx: usize) -> usize {
        let line = self.rope.line(idx);
        let len = line.len_chars();
        let mut stripped_len = len;

        if len > 0
            && (line.char(len.saturating_sub(1)) == '\n'
                || line.char(len.saturating_sub(1)) == '\r')
        {
            stripped_len -= 1;

            if len > 1
                && (line.char(len.saturating_sub(2)) == '\r'
                    || line.char(len.saturating_sub(2)) == '\n')
            {
                stripped_len -= 1;
            }
        }

        stripped_len
    }
}
