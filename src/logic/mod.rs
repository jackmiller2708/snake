pub mod food;
pub mod snake;

pub use food::{Food, FoodCommand};
pub use snake::{Direction, Point, Snake, SnakeCommand, SnakeEvent};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameState {
    Playing,
    Paused { selected: usize },
    GameOver { selected: usize },
}

#[derive(Debug, Clone)]
pub struct GameSnapshot {
    pub snake_body: Vec<Point>,
    pub food_pos: Point,
    pub score: u32,
    pub width: u16,
    pub height: u16,
}

pub enum WorldCommand {
    Tick,
    ChangeDirection(Direction),
}

pub enum WorldEvent {
    GameOver,
    ScoreIncreased(u32),
}

pub struct World {
    snake: Snake,
    food: Food,
    score: u32,
    width: u16,
    height: u16,
    is_over: bool,
}

impl World {
    pub fn new(width: u16, height: u16) -> Self {
        let mut snake = Snake::new(
            Point {
                x: width / 2,
                y: height / 2,
            },
            Direction::North,
        );
        snake.handle(SnakeCommand::Grow);
        snake.handle(SnakeCommand::Grow);

        let mut food = Food::new(Point { x: 5, y: 5 });
        let occupied: Vec<Point> = snake.body().iter().cloned().collect();
        food.handle(FoodCommand::Respawn {
            width,
            height,
            occupied,
        });

        Self {
            snake,
            food,
            score: 0,
            width,
            height,
            is_over: false,
        }
    }

    pub fn handle(&mut self, command: WorldCommand) -> Vec<WorldEvent> {
        let mut events = Vec::new();

        if self.is_over {
            return events;
        }

        match command {
            WorldCommand::ChangeDirection(dir) => {
                self.snake.handle(SnakeCommand::ChangeDirection(dir));
            }
            WorldCommand::Tick => {
                // 1. Predict next head position
                // We need to know the direction of the snake to predict the next move without moving it yet.
                // Or we can just move it and undo? No, let's look at Snake's direction.
                // Since direction is private, I'll add a getter or use a temporary move.
                // Actually, let's just use MoveForward and check collision AFTER moving.
                // If it collided, we mark game over.

                let snake_events = self.snake.handle(SnakeCommand::MoveForward);
                let head_pos = if let Some(SnakeEvent::HeadMoved(p)) = snake_events {
                    p
                } else {
                    self.snake.head()
                };

                // 2. Check collisions
                // Note: body() includes the new head now.
                // To check if he hit HIMSELF, we check if the head exists elsewhere in the body.
                let body = self.snake.body();
                let head_in_body_count = body.iter().filter(|&&p| p == head_pos).count();

                if head_in_body_count > 1
                    || head_pos.x == 0
                    || head_pos.x >= self.width - 1
                    || head_pos.y == 0
                    || head_pos.y >= self.height - 1
                {
                    self.is_over = true;
                    events.push(WorldEvent::GameOver);
                    return events;
                }

                // 3. Check food
                if head_pos == self.food.position() {
                    self.score += 10;
                    self.snake.handle(SnakeCommand::Grow);
                    events.push(WorldEvent::ScoreIncreased(self.score));

                    let occupied: Vec<Point> = self.snake.body().iter().cloned().collect();
                    self.food.handle(FoodCommand::Respawn {
                        width: self.width,
                        height: self.height,
                        occupied,
                    });
                }
            }
        }

        events
    }

    pub fn snapshot(&self) -> GameSnapshot {
        GameSnapshot {
            snake_body: self.snake.body().iter().cloned().collect(),
            food_pos: self.food.position(),
            score: self.score,
            width: self.width,
            height: self.height,
        }
    }

    pub fn resize(&mut self, width: u16, height: u16) {
        self.width = width;
        self.height = height;
        let food_pos = self.food.position();
        if food_pos.x >= width - 1 || food_pos.y >= height - 1 {
            let occupied: Vec<Point> = self.snake.body().iter().cloned().collect();
            self.food.handle(FoodCommand::Respawn {
                width,
                height,
                occupied,
            });
        }
    }
}
