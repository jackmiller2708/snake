use crate::engine::{Engine, input::Command};
use crate::logic::{GameState, World, WorldCommand, WorldEvent};
use std::io;

pub struct GameManager {
    engine: Engine,
    world: World,
    state: GameState,
}

impl GameManager {
    pub fn new() -> io::Result<Self> {
        let engine = Engine::new()?;
        let (w, h) = engine.dimensions();
        let world = World::new(w, h);

        Ok(Self {
            engine,
            world,
            state: GameState::Playing,
        })
    }

    pub fn run(&mut self) -> io::Result<()> {
        let mut needs_render = true;

        loop {
            // 1. Render if needed
            if needs_render {
                self.render()?;
                needs_render = false;
            }

            // 2. Determine wait timeout
            let timeout = if self.state == GameState::Playing {
                self.engine.time_until_next_tick()
            } else {
                std::time::Duration::from_millis(100)
            };

            // 3. Handle Input
            if let Some(cmd) = self.engine.poll_command(timeout) {
                needs_render = true; // Any input might change state/view
                match cmd {
                    Command::Quit => break,
                    Command::Resize(w, h) => {
                        let world_width = w / 2;
                        let world_height = h.saturating_sub(2); // Reserve top for score, bottom for legend

                        self.world.resize(world_width, world_height);
                        self.engine.reset_renderer(world_width, world_height);
                    }
                    Command::PauseToggle => {
                        if self.state == GameState::Playing {
                            self.state = GameState::Paused { selected: 0 };
                        } else if let GameState::Paused { .. } = self.state {
                            self.state = GameState::Playing;
                        }
                    }
                    Command::Confirm => {
                        if !self.handle_confirm()? {
                            break;
                        }
                    }
                    Command::Move(dir) => {
                        if self.state == GameState::Playing {
                            self.world.handle(WorldCommand::ChangeDirection(dir));
                        } else {
                            self.handle_navigation(dir);
                        }
                    }
                }
            }

            // 4. Handle Game Tick (GATED BY STATE)
            if self.state == GameState::Playing && self.engine.tick_ready() {
                needs_render = true;
                let events = self.world.handle(WorldCommand::Tick);
                for event in events {
                    match event {
                        WorldEvent::GameOver => {
                            self.state = GameState::GameOver { selected: 0 };
                        }
                        WorldEvent::ScoreIncreased(score) => {
                            self.engine.update_speed(score);
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn handle_navigation(&mut self, dir: crate::logic::snake::Direction) {
        use crate::logic::snake::Direction;
        match &mut self.state {
            GameState::Paused { selected } => {
                match dir {
                    Direction::North => *selected = selected.saturating_sub(1),
                    Direction::South => *selected = (*selected + 1).min(1), // Resume, Exit
                    _ => {}
                }
            }
            GameState::GameOver { selected } => {
                match dir {
                    Direction::North => *selected = selected.saturating_sub(1),
                    Direction::South => *selected = (*selected + 1).min(1), // Replay, Exit
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn handle_confirm(&mut self) -> io::Result<bool> {
        match self.state {
            GameState::Paused { selected } => {
                if selected == 0 {
                    self.state = GameState::Playing;
                } else {
                    return Ok(false); // Exit
                }
            }
            GameState::GameOver { selected } => {
                if selected == 0 {
                    // Replay
                    let (w, h) = self.engine.dimensions();
                    self.world = World::new(w, h);
                    self.engine.update_speed(0); // Reset movement speed
                    self.state = GameState::Playing;
                } else {
                    return Ok(false); // Exit
                }
            }
            _ => {}
        }
        Ok(true)
    }

    fn render(&mut self) -> io::Result<()> {
        let snapshot = self.world.snapshot();
        self.engine.render(&snapshot, &self.state)
    }
}
