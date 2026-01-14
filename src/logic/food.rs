use super::snake::Point;
use rand::Rng;

pub enum FoodCommand {
    Respawn {
        width: u16,
        height: u16,
        occupied: Vec<Point>,
    },
}

pub enum FoodEvent {
    Spawned,
}

pub struct Food {
    position: Point,
}

impl Food {
    pub fn new(initial_pos: Point) -> Self {
        Self {
            position: initial_pos,
        }
    }

    pub fn handle(&mut self, command: FoodCommand) -> FoodEvent {
        match command {
            FoodCommand::Respawn {
                width,
                height,
                occupied,
            } => {
                let mut rng = rand::thread_rng();
                loop {
                    let new_pos = Point {
                        x: rng.gen_range(1..width - 1),
                        y: rng.gen_range(1..height - 1),
                    };

                    if !occupied.contains(&new_pos) {
                        self.position = new_pos;
                        return FoodEvent::Spawned;
                    }
                }
            }
        }
    }

    pub fn position(&self) -> Point {
        self.position
    }
}
