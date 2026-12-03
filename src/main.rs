use std::{
    env,
    io::{Result, Stdout, stdout},
};

use crossterm::{
    ExecutableCommand,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use rnano::render;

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
