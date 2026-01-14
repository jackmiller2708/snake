use crossterm::{
    cursor, queue,
    style::{Color, Print, SetBackgroundColor, SetForegroundColor},
};
use std::io::{self, Write};

pub struct RenderContext<'a> {
    stdout: &'a mut io::Stdout,
    last_fg: Color,
    last_bg: Color,
}

impl<'a> RenderContext<'a> {
    pub fn new(stdout: &'a mut io::Stdout) -> Self {
        Self {
            stdout,
            last_fg: Color::Reset,
            last_bg: Color::Reset,
        }
    }

    pub fn draw_cell(
        &mut self,
        x: u16,
        y: u16,
        char: char,
        fg: Color,
        bg: Color,
    ) -> io::Result<()> {
        let draw_x = x * 2;
        let draw_y = y + 1; // Offset for scoreboard

        queue!(self.stdout, cursor::MoveTo(draw_x, draw_y))?;
        self.apply_style(fg, bg)?;

        // If it's a border character, double it for a solid line.
        // Otherwise, print char and a space to maintain the square cell look.
        if "═║╔╗╚╝".contains(char) {
            queue!(self.stdout, Print(char), Print(char))?;
        } else {
            queue!(self.stdout, Print(char), Print(' '))?;
        }
        Ok(())
    }

    pub fn draw_solid_cell(&mut self, x: u16, y: u16, color: Color) -> io::Result<()> {
        let draw_x = x * 2;
        let draw_y = y + 1;

        queue!(self.stdout, cursor::MoveTo(draw_x, draw_y))?;
        self.apply_style(Color::Reset, color)?;
        queue!(self.stdout, Print("  "))?;
        Ok(())
    }

    pub fn draw_string(
        &mut self,
        x: u16,
        y: u16,
        text: &str,
        fg: Color,
        bg: Color,
    ) -> io::Result<()> {
        queue!(self.stdout, cursor::MoveTo(x, y))?;
        self.apply_style(fg, bg)?;
        queue!(self.stdout, Print(text))?;
        Ok(())
    }

    pub fn apply_style(&mut self, fg: Color, bg: Color) -> io::Result<()> {
        if fg != self.last_fg {
            queue!(self.stdout, SetForegroundColor(fg))?;
            self.last_fg = fg;
        }
        if bg != self.last_bg {
            queue!(self.stdout, SetBackgroundColor(bg))?;
            self.last_bg = bg;
        }
        Ok(())
    }

    pub fn flush(&mut self) -> io::Result<()> {
        self.stdout.flush()
    }
}
