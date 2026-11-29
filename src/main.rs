use std::{
    env,
    io::{Result, Stdout, Write, stdout},
};

use crossterm::{
    ExecutableCommand, cursor,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    queue, style,
    terminal::{self, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use rnano::Editor;

struct TerminalGuard {
    out: Stdout,
}

impl TerminalGuard {
    fn new() -> Result<Self> {
        let mut out = stdout();
        terminal::enable_raw_mode()?;
        out.execute(EnterAlternateScreen)?;
        Ok(Self { out })
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = self.out.execute(LeaveAlternateScreen);
        let _ = terminal::disable_raw_mode();
    }
}

fn render(editor: &mut Editor, out: &mut Stdout) -> Result<()> {
    let (cols, rows) = terminal::size()?;
    let text_rows = rows.saturating_sub(2) as usize;
    let view_cols = cols as usize;

    if text_rows > 0 {
        if editor.cursor_row < editor.scroll_row {
            editor.scroll_row = editor.cursor_row;
        } else if editor.cursor_row >= editor.scroll_row + text_rows {
            editor.scroll_row = editor.cursor_row + 1 - text_rows;
        }
    }

    if view_cols > 0 {
        if editor.cursor_col < editor.scroll_col {
            editor.scroll_col = editor.cursor_col;
        } else if editor.cursor_col >= editor.scroll_col + view_cols {
            editor.scroll_col = editor.cursor_col + 1 - view_cols;
        }
    }

    queue!(
        out,
        cursor::Hide,
        cursor::MoveTo(0, 0),
        terminal::Clear(ClearType::All),
    )?;

    for screen_row in 0..text_rows {
        let file_row = editor.scroll_row + screen_row;
        queue!(out, cursor::MoveTo(0, screen_row as u16))?;
        if let Some(line) = editor.lines.get(file_row) {
            let visible: String = line
                .chars()
                .skip(editor.scroll_col)
                .take(view_cols)
                .collect();
            queue!(out, style::Print(visible))?;
        }
    }

    let name = editor.file_name.as_deref().unwrap_or("[New Buffer]");
    let dirty_marker = if editor.is_dirty { " *" } else { "" };
    let status_text = format!(
        "{}{} | Ln {}, Col {} | {}",
        name,
        dirty_marker,
        editor.cursor_row + 1,
        editor.cursor_col + 1,
        editor.status
    );
    let status_clipped: String = status_text.chars().take(view_cols).collect();

    if rows >= 2 {
        queue!(
            out,
            cursor::MoveTo(0, rows - 2),
            style::Print(status_clipped),
            cursor::MoveTo(0, rows - 1),
            style::Print("^S Save    ^Q Quit    Arrows Move"),
        )?;
    }

    if text_rows > 0 && view_cols > 0 {
        let screen_cursor_row = editor.cursor_row.saturating_sub(editor.scroll_row) as u16;
        let screen_cursor_col = editor.cursor_col.saturating_sub(editor.scroll_col) as u16;
        queue!(
            out,
            cursor::MoveTo(screen_cursor_col, screen_cursor_row),
            cursor::Show,
        )?;
    }

    out.flush()
}

fn main() -> Result<()> {
    let mut guard = TerminalGuard::new()?;

    let file_name = env::args().nth(1);
    let mut editor = rnano::Editor::open(file_name);

    loop {
        render(&mut editor, &mut guard.out)?;
        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press
                && key.modifiers.contains(KeyModifiers::CONTROL)
                && matches!(key.code, KeyCode::Char('q') | KeyCode::Char('Q'))
            {
                if editor.is_dirty {
                    editor.status = String::from("◉ Save before close");
                    continue;
                }
                break;
            }
            if key.kind == KeyEventKind::Press
                && key.modifiers.contains(KeyModifiers::CONTROL)
                && matches!(key.code, KeyCode::Char('s') | KeyCode::Char('S'))
            {
                editor.save_doc();
                continue;
            }

            match key.code {
                KeyCode::Up => editor.move_up(),
                KeyCode::Down => editor.move_down(),
                KeyCode::Left => editor.move_left(),
                KeyCode::Right => editor.move_right(),
                KeyCode::Delete => editor.delete(),
                KeyCode::Backspace => editor.backspace(),
                KeyCode::Enter => editor.new_line(),
                KeyCode::Char(c) => editor.insert_char(c),
                _ => {}
            }
        }
    }

    Ok(())
}
