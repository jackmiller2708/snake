use crate::logic::snake::Direction;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use std::time::Duration;

pub enum Command {
    Quit,
    Move(Direction),
    Resize(u16, u16),
    Confirm,
    PauseToggle,
}

pub struct InputHandler;

impl InputHandler {
    pub fn poll_command(timeout: Duration) -> Option<Command> {
        if event::poll(timeout).ok()? {
            let ev = event::read().ok()?;
            if let Event::Key(KeyEvent { code, kind, .. }) = ev {
                // Only process key press events to avoid double-triggering on release
                if kind != KeyEventKind::Press {
                    return None;
                }
                return match code {
                    KeyCode::Esc | KeyCode::Char('p') => Some(Command::PauseToggle),
                    KeyCode::Enter | KeyCode::Char(' ') => Some(Command::Confirm),
                    KeyCode::Up | KeyCode::Char('w') => Some(Command::Move(Direction::North)),
                    KeyCode::Down | KeyCode::Char('s') => Some(Command::Move(Direction::South)),
                    KeyCode::Left | KeyCode::Char('a') => Some(Command::Move(Direction::West)),
                    KeyCode::Right | KeyCode::Char('d') => Some(Command::Move(Direction::East)),
                    KeyCode::Char('q') => Some(Command::Quit),
                    _ => None,
                };
            } else if let Event::Resize(w, h) = ev {
                return Some(Command::Resize(w, h));
            }
        }
        None
    }
}
