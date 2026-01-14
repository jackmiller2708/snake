use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: u16,
    pub y: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

impl Direction {
    pub fn opposite(&self) -> Self {
        match self {
            Direction::North => Direction::South,
            Direction::South => Direction::North,
            Direction::East => Direction::West,
            Direction::West => Direction::East,
        }
    }
}

pub enum SnakeCommand {
    MoveForward,
    ChangeDirection(Direction),
    Grow,
}

pub enum SnakeEvent {
    HeadMoved(Point),
    BodyUpdated,
}

pub struct Snake {
    body: VecDeque<Point>,
    direction: Direction,
}

impl Snake {
    pub fn new(start_pos: Point, initial_dir: Direction) -> Self {
        let mut body = VecDeque::new();
        body.push_back(start_pos);
        Self {
            body,
            direction: initial_dir,
        }
    }

    pub fn handle(&mut self, command: SnakeCommand) -> Option<SnakeEvent> {
        match command {
            SnakeCommand::MoveForward => {
                let head = self.body.front().unwrap();
                let new_head = match self.direction {
                    Direction::North => Point {
                        x: head.x,
                        y: head.y.saturating_sub(1),
                    },
                    Direction::South => Point {
                        x: head.x,
                        y: head.y + 1,
                    },
                    Direction::West => Point {
                        x: head.x.saturating_sub(1),
                        y: head.y,
                    },
                    Direction::East => Point {
                        x: head.x + 1,
                        y: head.y,
                    },
                };

                self.body.push_front(new_head);
                self.body.pop_back();
                Some(SnakeEvent::HeadMoved(new_head))
            }
            SnakeCommand::ChangeDirection(new_dir) => {
                if new_dir != self.direction.opposite() {
                    self.direction = new_dir;
                }
                None
            }
            SnakeCommand::Grow => {
                let tail = *self.body.back().unwrap();
                self.body.push_back(tail);
                Some(SnakeEvent::BodyUpdated)
            }
        }
    }

    pub fn body(&self) -> &VecDeque<Point> {
        &self.body
    }

    pub fn head(&self) -> Point {
        *self.body.front().expect("Snake must have a head")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_snake_movement() {
        let mut snake = Snake::new(Point { x: 10, y: 10 }, Direction::East);
        snake.handle(SnakeCommand::MoveForward);
        assert_eq!(snake.head(), Point { x: 11, y: 10 });
        assert_eq!(snake.body.len(), 1);
    }

    #[test]
    fn test_snake_growth() {
        let mut snake = Snake::new(Point { x: 10, y: 10 }, Direction::East);
        snake.handle(SnakeCommand::Grow);
        assert_eq!(snake.body.len(), 2);
    }

    #[test]
    fn test_direction_prevent_180() {
        let mut snake = Snake::new(Point { x: 10, y: 10 }, Direction::East);
        snake.handle(SnakeCommand::ChangeDirection(Direction::West));
        assert_eq!(snake.direction, Direction::East); // Should NOT change

        snake.handle(SnakeCommand::ChangeDirection(Direction::North));
        assert_eq!(snake.direction, Direction::North); // SHOULD change
    }
}
