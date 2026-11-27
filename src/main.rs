mod lib;
use std::{
    env,
    io::{Result, Stdout, Write, stdout},
};

use crossterm::{
    ExecutableCommand, cursor,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    queue, style,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};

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

fn main() -> Result<()> {
    let mut guard = TerminalGuard::new()?;

    let file_name = env::args().nth(1);
    let mut editor = lib::Editor::open(file_name);

    loop {
        queue!(
            guard.out,
            cursor::MoveTo(0, 0),
            terminal::Clear(terminal::ClearType::All),
        )?;

        for (i, line) in editor.lines.iter().enumerate() {
            queue!(guard.out, cursor::MoveTo(0, i as u16), style::Print(line))?;
        }
        queue!(
            guard.out,
            cursor::MoveTo(0, 20),
            style::Print(format!(
                "{} | Ln {}, Col {}",
                &editor.status,
                editor.cursor_row + 1,
                editor.cursor_col + 1
            )),
            cursor::MoveTo(editor.cursor_col as u16, editor.cursor_row as u16)
        )?;

        guard.out.flush()?;
        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press
                && key.modifiers.contains(KeyModifiers::CONTROL)
                && matches!(key.code, KeyCode::Char('q') | KeyCode::Char('Q'))
            {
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
