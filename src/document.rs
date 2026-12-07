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
        let start = self.scroll_offset.1.min(total_lines);
        let end = start + (height as usize).min(total_lines);
        (start..end)
            .map(|line_idx| {
                let line_slice = self.rope.line(line_idx);

                let len = line_slice.len_chars();
                let trimmed = if len > 0 && line_slice.char(len - 1) == '\n' {
                    if len > 1 && line_slice.char(len - 2) == '\r' {
                        let line_s = line_slice.slice(..len - 2);

                        line_s
                            .slice(
                                self.scroll_offset.0.min(line_s.len_chars())
                                    ..(width as usize + self.scroll_offset.0)
                                        .min(line_s.len_chars()),
                            )
                            .to_string()
                    } else {
                        let line_s = line_slice.slice(..len - 1);

                        line_s
                            .slice(
                                self.scroll_offset.0.min(line_s.len_chars())
                                    ..(width as usize + self.scroll_offset.0)
                                        .min(line_s.len_chars()),
                            )
                            .to_string()
                    }
                } else {
                    line_slice
                        .slice(
                            self.scroll_offset.0.min(line_slice.len_chars())
                                ..(width as usize + self.scroll_offset.0)
                                    .min(line_slice.len_chars()),
                        )
                        .to_string()
                };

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
