use std::fs;

pub struct Editor {
    pub file_name: Option<String>,
    pub lines: Vec<String>,
    pub status: String,
    pub cursor_row: usize,
    pub cursor_col: usize,
    pub is_dirty: bool,
    pub scroll_row: usize,
    pub scroll_col: usize,
}

impl Editor {
    pub fn open(path: Option<String>) -> Self {
        let (lines, status) = match &path {
            Some(p) => match fs::read_to_string(p) {
                Ok(content) => {
                    let mut lines_v: Vec<String> = content.lines().map(|l| l.to_string()).collect();
                    if lines_v.is_empty() {
                        lines_v.push(String::new());
                    }
                    (lines_v, format!("Opened: {}", p))
                }
                Err(_) => (vec![String::new()], format!("New file {}", p)),
            },
            None => (vec![String::new()], String::from("New buffer")),
        };
        Editor {
            file_name: path,
            lines,
            status,
            cursor_row: 0,
            cursor_col: 0,
            is_dirty: false,
            scroll_row: 0,
            scroll_col: 0,
        }
    }

    fn current_line_len(&self) -> usize {
        self.lines[self.cursor_row].chars().count()
    }

    fn clamp_col(&mut self) {
        let len = self.current_line_len();
        if self.cursor_col > len {
            self.cursor_col = len;
        }
    }

    pub fn move_up(&mut self) {
        if self.cursor_row > 0 {
            self.cursor_row -= 1;
            self.clamp_col();
        }
    }
    pub fn move_down(&mut self) {
        if self.cursor_row + 1 < self.lines.len() {
            self.cursor_row += 1;
            self.clamp_col();
        }
    }
    pub fn move_left(&mut self) {
        if self.cursor_col > 0 {
            self.cursor_col -= 1;
        } else if self.cursor_row > 0 {
            self.cursor_row -= 1;
            self.cursor_col = self.current_line_len();
        }
    }
    pub fn move_right(&mut self) {
        if self.cursor_col < self.current_line_len() {
            self.cursor_col += 1;
        } else if self.cursor_row + 1 < self.lines.len() {
            self.cursor_col = 0;
            self.cursor_row += 1;
        }
    }

    fn get_char_idx(line: &str, col: usize) -> usize {
        line.char_indices()
            .nth(col)
            .map(|(i, _)| i)
            .unwrap_or(line.len())
    }
    pub fn insert_char(&mut self, ch: char) {
        let char_at_idx = Self::get_char_idx(&self.lines[self.cursor_row], self.cursor_col);
        self.lines[self.cursor_row].insert(char_at_idx, ch);
        self.cursor_col += 1;
        self.is_dirty = true;
    }

    pub fn delete(&mut self) {
        if self.lines[self.cursor_row].len() > self.cursor_col {
            let start = Self::get_char_idx(&self.lines[self.cursor_row], self.cursor_col);
            let end = Self::get_char_idx(&self.lines[self.cursor_row], self.cursor_col + 1);
            self.lines[self.cursor_row].replace_range(start..end, "");
            self.is_dirty = true;
        } else if self.lines.len() > self.cursor_row {
            if self.cursor_row > 0 && self.cursor_col > 0 {
                let next_line = self.lines.remove(self.cursor_row + 1);
                self.lines[self.cursor_row].push_str(&next_line);
                self.is_dirty = true;
            }
        }
    }

    pub fn backspace(&mut self) {
        if self.cursor_col > 0 {
            let start = Self::get_char_idx(&self.lines[self.cursor_row], self.cursor_col - 1);
            let end = Self::get_char_idx(&self.lines[self.cursor_row], self.cursor_col);
            self.lines[self.cursor_row].replace_range(start..end, "");
            self.cursor_col -= 1;
            self.is_dirty = true;
        } else if self.cursor_row > 0 {
            let prev_line = self.lines.remove(self.cursor_row);
            self.cursor_row -= 1;
            let prev_len = self.current_line_len();
            self.lines[self.cursor_row].push_str(&prev_line);
            self.cursor_col = prev_len;
            self.is_dirty = true;
        }
    }
    pub fn new_line(&mut self) {
        let cidx = Self::get_char_idx(&self.lines[self.cursor_row], self.cursor_col);

        let right_half = self.lines[self.cursor_row][cidx..].to_string();
        self.lines[self.cursor_row].truncate(cidx);
        self.cursor_row += 1;
        self.cursor_col = 0;
        self.lines.insert(self.cursor_row, right_half);
        self.is_dirty = true;
    }

    pub fn save_doc(&mut self) {
        let mut doc = self.lines.join("\n");
        doc.push('\n');

        let Some(ref path) = self.file_name else {
            self.status = String::from("No file name provied");
            return;
        };
        match fs::write(path, doc) {
            Ok(_) => {
                self.status = format!("Wrote {}", path);
                self.is_dirty = false;
            }
            Err(e) => {
                self.status = format!("Save failed: {}", e);
            }
        }
    }
}
