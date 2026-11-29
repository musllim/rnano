mod lib;
use std::{
    env,
    error::Error,
    io::{Result, Stdout, Write, stdout},
};

use crossterm::{
    ExecutableCommand, cursor,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    queue, style,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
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

fn render(editor: &rnano::Editor, out: &mut Stdout) -> Result<()> {
    queue!(
        out,
        cursor::MoveTo(0, 0),
        terminal::Clear(terminal::ClearType::All),
    )?;

    for (i, line) in editor.lines.iter().enumerate() {
        queue!(out, cursor::MoveTo(0, i as u16), style::Print(line))?;
    }
    queue!(
        out,
        cursor::MoveTo(0, 20),
        style::Print(format!(
            "{} | Ln {}, Col {}",
            &editor.status,
            editor.cursor_row + 1,
            editor.cursor_col + 1
        )),
        cursor::MoveTo(editor.cursor_col as u16, editor.cursor_row as u16)
    )?;

    out.flush()?;
    Ok(())
}

fn main() -> Result<()> {
    let mut guard = TerminalGuard::new()?;

    let file_name = env::args().nth(1);
    let mut editor = rnano::Editor::open(file_name);

    loop {
        render(&editor, &mut guard.out)?;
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
