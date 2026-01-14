mod engine;
mod game;
mod logic;

use game::GameManager;

fn main() -> std::io::Result<()> {
    let mut manager = GameManager::new()?;
    manager.run()?;
    Ok(())
}
