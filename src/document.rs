use ratatui::text::Line;
use ropey::Rope;
use std::fs::File;
use std::io::BufReader;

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

                let len = line_slice.len_chars();
                let scroll_x = self.scroll_offset.0;
                let mut visible_len = len;

                if len > 0
                    && (line_slice.char(len.saturating_sub(1)) == '\n'
                        || line_slice.char(len.saturating_sub(1)) == '\r')
                {
                    visible_len -= 1;
                    if len > 1
                        && (line_slice.char(len.saturating_sub(2)) == '\r'
                            || line_slice.char(len.saturating_sub(2)) == '\n')
                    {
                        visible_len -= 1;
                    }
                }

                let trimmed = line_slice
                    .slice(..visible_len)
                    .slice(scroll_x.min(visible_len)..(width + scroll_x).min(visible_len))
                    .to_string();

                Line::from(trimmed)
            })
            .collect()
    }

    pub fn lines_len(&self) -> usize {
        self.rope.len_lines()
    }

    pub fn line_len(&self, idx: usize) -> usize {
        self.rope.line(idx).len_chars()
    }
}
