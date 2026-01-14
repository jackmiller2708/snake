use crate::engine::renderer::{SubRenderer, context::RenderContext};
use crate::logic::{GameSnapshot, GameState};
use crossterm::style::Color;
use std::io;

pub struct BorderRenderer;
impl BorderRenderer {
    pub fn new() -> Self {
        Self
    }
}
impl SubRenderer for BorderRenderer {
    fn render(
        &mut self,
        ctx: &mut RenderContext,
        snapshot: &GameSnapshot,
        _state: &GameState,
    ) -> io::Result<()> {
        let border_color = Color::Blue;
        let w = snapshot.width;
        let h = snapshot.height;

        for x in 0..w {
            ctx.draw_cell(x, 0, '═', border_color, Color::Reset)?;
            ctx.draw_cell(x, h - 1, '═', border_color, Color::Reset)?;
        }
        for y in 0..h {
            ctx.draw_cell(0, y, '║', border_color, Color::Reset)?;
            ctx.draw_cell(w - 1, y, '║', border_color, Color::Reset)?;
        }
        ctx.draw_cell(0, 0, '╔', border_color, Color::Reset)?;
        ctx.draw_cell(w - 1, 0, '╗', border_color, Color::Reset)?;
        ctx.draw_cell(0, h - 1, '╚', border_color, Color::Reset)?;
        ctx.draw_cell(w - 1, h - 1, '╝', border_color, Color::Reset)?;
        Ok(())
    }
}

pub struct DashboardRenderer;
impl DashboardRenderer {
    pub fn new() -> Self {
        Self
    }
}
impl SubRenderer for DashboardRenderer {
    fn render(
        &mut self,
        ctx: &mut RenderContext,
        snapshot: &GameSnapshot,
        state: &GameState,
    ) -> io::Result<()> {
        // Score
        ctx.draw_string(
            2,
            0,
            &format!(" Score: {} ", snapshot.score),
            Color::Yellow,
            Color::Reset,
        )?;

        // Legend
        let hints = match state {
            GameState::Playing => " [Arrows/WASD]: Move | [P/Esc]: Pause ",
            _ => " [Up/Down]: Navigate | [Enter/Space]: Select ",
        };
        ctx.draw_string(
            0,
            snapshot.height as u16 + 1,
            hints,
            Color::DarkGrey,
            Color::Reset,
        )?;
        Ok(())
    }
}

pub struct MenuRenderer;
impl MenuRenderer {
    pub fn new() -> Self {
        Self
    }

    fn draw_box(
        &self,
        ctx: &mut RenderContext,
        x: u16,
        y: u16,
        w: u16,
        h: u16,
        title: &str,
    ) -> io::Result<()> {
        ctx.apply_style(Color::Cyan, Color::Reset)?;
        for row in 0..h {
            ctx.draw_string(
                x,
                y + row,
                &" ".repeat(w as usize),
                Color::Reset,
                Color::Reset,
            )?; // Clear background
            if row == 0 {
                ctx.draw_string(
                    x,
                    y,
                    &format!("╔{}╗", "═".repeat(w as usize - 2)),
                    Color::Cyan,
                    Color::Reset,
                )?;
            } else if row == h - 1 {
                ctx.draw_string(
                    x,
                    y + row,
                    &format!("╚{}╝", "═".repeat(w as usize - 2)),
                    Color::Cyan,
                    Color::Reset,
                )?;
            } else {
                ctx.draw_string(x, y + row, "║", Color::Cyan, Color::Reset)?;
                ctx.draw_string(x + w - 1, y + row, "║", Color::Cyan, Color::Reset)?;
            }
        }
        let title_x = x + (w - title.len() as u16) / 2;
        ctx.draw_string(title_x, y, title, Color::Cyan, Color::Reset)?;
        Ok(())
    }
}

impl SubRenderer for MenuRenderer {
    fn render(
        &mut self,
        ctx: &mut RenderContext,
        snapshot: &GameSnapshot,
        state: &GameState,
    ) -> io::Result<()> {
        let (title, options, selected) = match state {
            GameState::Paused { selected } => (" PAUSED ", vec!["Resume", "Exit"], *selected),
            GameState::GameOver { selected } => (" GAME OVER ", vec!["Replay", "Exit"], *selected),
            _ => return Ok(()),
        };

        let menu_w = 26;
        let menu_h = options.len() as u16 + 4;
        let start_x = (snapshot.width * 2 - menu_w) / 2;
        let start_y = (snapshot.height - menu_h) / 2 + 1;

        self.draw_box(ctx, start_x, start_y, menu_w, menu_h, title)?;

        for (i, opt) in options.iter().enumerate() {
            let text = if i == selected {
                format!(" > {} < ", opt)
            } else {
                format!("   {}   ", opt)
            };
            let opt_x = start_x + (menu_w - text.len() as u16) / 2;
            let (fg, bg) = if i == selected {
                (Color::Black, Color::White)
            } else {
                (Color::White, Color::Reset)
            };
            ctx.draw_string(opt_x, start_y + 2 + i as u16, &text, fg, bg)?;
        }

        Ok(())
    }
}
