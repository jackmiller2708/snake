use crate::engine::renderer::{SubRenderer, context::RenderContext};
use crate::logic::{GameSnapshot, GameState};
use crossterm::style::Color;
use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub char: char,
    pub fg: Color,
    pub bg: Color,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            char: ' ',
            fg: Color::Reset,
            bg: Color::Reset,
        }
    }
}

pub struct WorldRenderer {
    width: u16,
    height: u16,
    current_buffer: Vec<Cell>,
    last_buffer: Vec<Cell>,
    force_all: bool,
}

impl WorldRenderer {
    pub fn new(width: u16, height: u16) -> Self {
        let size = (width * height) as usize;
        Self {
            width,
            height,
            current_buffer: vec![Cell::default(); size],
            last_buffer: vec![Cell::default(); size],
            force_all: true,
        }
    }

    pub fn reset_size(&mut self, width: u16, height: u16) {
        let size = (width * height) as usize;
        self.width = width;
        self.height = height;
        self.current_buffer = vec![Cell::default(); size];
        self.last_buffer = vec![Cell::default(); size];
        self.force_all = true;
    }

    pub fn force_next_render(&mut self) {
        self.force_all = true;
    }

    fn set_cell(&mut self, x: u16, y: u16, cell: Cell) {
        if x < self.width && y < self.height {
            self.current_buffer[(y * self.width + x) as usize] = cell;
        }
    }

    fn prepare_buffer(&mut self, snapshot: &GameSnapshot) {
        for cell in self.current_buffer.iter_mut() {
            *cell = Cell::default();
        }

        // 1. Food
        self.set_cell(
            snapshot.food_pos.x,
            snapshot.food_pos.y,
            Cell {
                char: '■',
                fg: Color::Red,
                bg: Color::Reset,
            },
        );

        // 2. Snake
        for (i, p) in snapshot.snake_body.iter().enumerate() {
            let (char, fg) = if i == 0 {
                ('■', Color::Green)
            } else {
                ('■', Color::DarkGreen)
            };
            self.set_cell(
                p.x,
                p.y,
                Cell {
                    char,
                    fg,
                    bg: Color::Reset,
                },
            );
        }
    }
}

impl SubRenderer for WorldRenderer {
    fn render(
        &mut self,
        ctx: &mut RenderContext,
        snapshot: &GameSnapshot,
        _state: &GameState,
    ) -> io::Result<()> {
        self.prepare_buffer(snapshot);

        for y in 0..self.height {
            for x in 0..self.width {
                let idx = (y * self.width + x) as usize;
                let current = self.current_buffer[idx];
                let last = self.last_buffer[idx];

                if self.force_all || current != last {
                    if current.char == '■' {
                        ctx.draw_solid_cell(x, y, current.fg)?;
                    } else if current.char == ' ' {
                        ctx.draw_solid_cell(x, y, Color::Reset)?;
                    } else {
                        ctx.draw_cell(x, y, current.char, current.fg, current.bg)?;
                    }
                }
            }
        }

        self.last_buffer.copy_from_slice(&self.current_buffer);
        self.force_all = false;
        Ok(())
    }
}
