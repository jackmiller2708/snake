mod clock;
pub mod input;
pub mod renderer;
mod terminal;

use crate::logic::{GameSnapshot, GameState};
use clock::Clock;
use input::{Command, InputHandler};
use renderer::Renderer;
use std::io;
use terminal::TerminalManager;

pub struct Engine {
    _terminal: TerminalManager,
    renderer: Renderer,
    clock: Clock,
}

impl Engine {
    pub fn new() -> io::Result<Self> {
        let terminal = TerminalManager::new()?;
        let (term_width, term_height) = crossterm::terminal::size()?;

        let world_width = term_width / 2;
        // Reserve top for score (1), bottom for legend (1)
        let world_height = term_height.saturating_sub(2);

        Ok(Self {
            _terminal: terminal,
            renderer: Renderer::new(world_width, world_height),
            clock: Clock::new(150),
        })
    }

    pub fn dimensions(&self) -> (u16, u16) {
        let (w, h) = crossterm::terminal::size().unwrap_or((80, 24));
        let world_width = w / 2;
        let world_height = h.saturating_sub(2);
        (world_width, world_height)
    }

    pub fn poll_command(&self, timeout: std::time::Duration) -> Option<Command> {
        InputHandler::poll_command(timeout)
    }

    pub fn time_until_next_tick(&self) -> std::time::Duration {
        self.clock.time_until_next_tick()
    }

    pub fn tick_ready(&mut self) -> bool {
        self.clock.tick_ready()
    }

    pub fn render(&mut self, snapshot: &GameSnapshot, state: &GameState) -> io::Result<()> {
        self.renderer.draw(snapshot, state)
    }

    pub fn reset_renderer(&mut self, width: u16, height: u16) {
        self.renderer.reset_size(width, height);
    }

    pub fn update_speed(&mut self, score: u32) {
        // Increase speed every 5 points
        let new_interval = 150u64.saturating_sub((score as u64 / 5) * 10).max(50);
        self.clock.set_interval(new_interval);
    }
}
