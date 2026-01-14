pub mod context;
pub mod ui;
pub mod world;

use self::context::RenderContext;
use self::ui::{BorderRenderer, DashboardRenderer, MenuRenderer};
use self::world::WorldRenderer;
use crate::logic::{GameSnapshot, GameState};
use crossterm::execute;
use std::io;

pub trait SubRenderer {
    fn render(
        &mut self,
        ctx: &mut RenderContext,
        snapshot: &GameSnapshot,
        state: &GameState,
    ) -> io::Result<()>;
}

pub struct Renderer {
    world: WorldRenderer,
    menu: MenuRenderer,
    dashboard: DashboardRenderer,
    borders: BorderRenderer,
    last_state: Option<GameState>,
    initialized: bool,
}

impl Renderer {
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            world: WorldRenderer::new(width, height),
            menu: MenuRenderer::new(),
            dashboard: DashboardRenderer::new(),
            borders: BorderRenderer::new(),
            last_state: None,
            initialized: false,
        }
    }

    pub fn reset_size(&mut self, width: u16, height: u16) {
        self.world.reset_size(width, height);
        self.initialized = false;
    }

    pub fn draw(&mut self, snapshot: &GameSnapshot, state: &GameState) -> io::Result<()> {
        let mut stdout = io::stdout();

        // Trace state changes to handle layering correctly
        if Some(*state) != self.last_state {
            self.last_state = Some(*state);
            // Force WorldRenderer to redraw everything to overwrite previous UI overlays/debris
            self.world.force_next_render();
        }

        if !self.initialized {
            // Only clear the VERY first time the renderer starts
            execute!(
                stdout,
                crossterm::terminal::Clear(crossterm::terminal::ClearType::All),
                crossterm::cursor::Hide
            )?;
            self.initialized = true;
        }

        let mut ctx = RenderContext::new(&mut stdout);

        // 2. Orchestrate Sub-Renderers (Strict Layering)
        self.borders.render(&mut ctx, snapshot, state)?;
        self.world.render(&mut ctx, snapshot, state)?;
        self.dashboard.render(&mut ctx, snapshot, state)?;
        self.menu.render(&mut ctx, snapshot, state)?;

        ctx.flush()?;
        Ok(())
    }
}
