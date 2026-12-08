use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub fn opposite(self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }

    pub fn delta(self) -> (i32, i32) {
        match self {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameMode {
    ClassicWalls,
    WrapAround,
}

impl GameMode {
    pub fn toggle(self) -> Self {
        match self {
            GameMode::ClassicWalls => GameMode::WrapAround,
            GameMode::WrapAround => GameMode::ClassicWalls,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            GameMode::ClassicWalls => "Classic",
            GameMode::WrapAround => "Wrap",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameStatus {
    Menu,
    Playing,
    Paused,
    GameOver,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TickEvent {
    Moved,
    AteFood,
    AteBonusFood,
    GameOver,
    Ignored,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BonusFood {
    pub pos: Point,
    pub ticks_remaining: u32,
    pub points: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameConfig {
    pub width: i32,
    pub height: i32,
    pub mode: GameMode,
    pub speed_level: u8,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            width: 20,
            height: 16,
            mode: GameMode::ClassicWalls,
            speed_level: 3,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnakeGame {
    pub config: GameConfig,
    pub status: GameStatus,
    pub snake: VecDeque<Point>,
    pub direction: Direction,
    input_queue: VecDeque<Direction>,
    pub food: Point,
    pub bonus_food: Option<BonusFood>,
    pub score: u32,
    pub high_score: u32,
    pub ticks: u64,
    pub foods_eaten: u32,
    rng_state: u64,
}

impl SnakeGame {
    pub fn new(config: GameConfig) -> Self {
        Self::with_seed(config, 0x5EED_2000_CAFE_BABE)
    }

    pub fn with_seed(mut config: GameConfig, seed: u64) -> Self {
        config.width = config.width.clamp(8, 40);
        config.height = config.height.clamp(8, 32);
        config.speed_level = config.speed_level.clamp(1, 5);

        let mut game = Self {
            config,
            status: GameStatus::Menu,
            snake: VecDeque::new(),
            direction: Direction::Right,
            input_queue: VecDeque::with_capacity(2),
            food: Point::new(0, 0),
            bonus_food: None,
            score: 0,
            high_score: 0,
            ticks: 0,
            foods_eaten: 0,
            rng_state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        };
        game.reset_board();
        game
    }

    fn reset_board(&mut self) {
        self.snake.clear();
        let cx = self.config.width / 2;
        let cy = self.config.height / 2;
        self.snake.push_back(Point::new(cx, cy));
        self.snake.push_back(Point::new(cx - 1, cy));
        self.snake.push_back(Point::new(cx - 2, cy));
        self.direction = Direction::Right;
        self.input_queue.clear();
        self.bonus_food = None;
        self.score = 0;
        self.ticks = 0;
        self.foods_eaten = 0;
        self.spawn_food();
    }

    pub fn start(&mut self) {
        self.reset_board();
        self.status = GameStatus::Playing;
    }

    pub fn toggle_pause(&mut self) {
        match self.status {
            GameStatus::Playing => self.status = GameStatus::Paused,
            GameStatus::Paused => self.status = GameStatus::Playing,
            GameStatus::Menu | GameStatus::GameOver => {}
        }
    }

    pub fn set_mode(&mut self, mode: GameMode) {
        self.config.mode = mode;
    }

    pub fn set_speed_level(&mut self, level: u8) {
        self.config.speed_level = level.clamp(1, 5);
    }

    pub fn queue_direction(&mut self, dir: Direction) -> bool {
        if self.status != GameStatus::Playing {
            return false;
        }
        let last_planned = self.input_queue.back().copied().unwrap_or(self.direction);
        if dir == last_planned || dir == last_planned.opposite() {
            return false;
        }
        if self.input_queue.len() >= 2 {
            return false;
        }
        self.input_queue.push_back(dir);
        true
    }

    pub fn tick_interval_secs(&self) -> f32 {
        let base = match self.config.speed_level {
            1 => 0.24,
            2 => 0.19,
            3 => 0.145,
            4 => 0.11,
            _ => 0.082,
        };
        let speed_up = (self.foods_eaten as f32 * 0.002).min(0.035);
        (base - speed_up).max(0.055)
    }

    pub fn tick(&mut self) -> TickEvent {
        if self.status != GameStatus::Playing {
            return TickEvent::Ignored;
        }

        if let Some(next_dir) = self.input_queue.pop_front() {
            self.direction = next_dir;
        }

        let head = match self.snake.front().copied() {
            Some(h) => h,
            None => return TickEvent::Ignored,
        };

        let (dx, dy) = self.direction.delta();
        let mut nx = head.x + dx;
        let mut ny = head.y + dy;

        match self.config.mode {
            GameMode::ClassicWalls => {
                if nx < 0 || nx >= self.config.width || ny < 0 || ny >= self.config.height {
                    self.status = GameStatus::GameOver;
                    return TickEvent::GameOver;
                }
            }
            GameMode::WrapAround => {
                nx = nx.rem_euclid(self.config.width);
                ny = ny.rem_euclid(self.config.height);
            }
        }

        let next_head = Point::new(nx, ny);
        let will_eat_food = next_head == self.food;
        let will_eat_bonus = self.bonus_food.map(|b| b.pos == next_head).unwrap_or(false);

        // Tail vacates its cell unless the snake grows this tick.
        let body_len_to_check = if will_eat_food || will_eat_bonus {
            self.snake.len()
        } else {
            self.snake.len().saturating_sub(1)
        };

        if self
            .snake
            .iter()
            .take(body_len_to_check)
            .any(|&seg| seg == next_head)
        {
            self.status = GameStatus::GameOver;
            return TickEvent::GameOver;
        }

        self.snake.push_front(next_head);
        self.ticks += 1;

        if let Some(mut bonus) = self.bonus_food {
            if will_eat_bonus {
                self.score += bonus.points;
                if self.score > self.high_score {
                    self.high_score = self.score;
                }
                self.bonus_food = None;
                return TickEvent::AteBonusFood;
            } else if bonus.ticks_remaining <= 1 {
                self.bonus_food = None;
            } else {
                bonus.ticks_remaining -= 1;
                self.bonus_food = Some(bonus);
            }
        }

        if will_eat_food {
            self.foods_eaten += 1;
            self.score += 10 * self.config.speed_level as u32;
            if self.score > self.high_score {
                self.high_score = self.score;
            }
            self.spawn_food();
            if self.foods_eaten % 5 == 0 && self.bonus_food.is_none() {
                self.spawn_bonus_food();
            }
            TickEvent::AteFood
        } else {
            self.snake.pop_back();
            TickEvent::Moved
        }
    }

    fn next_rand(&mut self) -> u64 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        x
    }

    fn random_free_cell(&mut self) -> Option<Point> {
        let total = (self.config.width * self.config.height) as usize;
        let occupied = self.snake.len() + usize::from(self.bonus_food.is_some());
        if occupied >= total {
            return None;
        }

        let mut free_cells = Vec::with_capacity(total - occupied);
        for y in 0..self.config.height {
            for x in 0..self.config.width {
                let p = Point::new(x, y);
                let is_snake = self.snake.iter().any(|&s| s == p);
                let is_food = p == self.food;
                let is_bonus = self.bonus_food.map(|b| b.pos == p).unwrap_or(false);
                if !is_snake && !is_food && !is_bonus {
                    free_cells.push(p);
                }
            }
        }

        if free_cells.is_empty() {
            None
        } else {
            let idx = (self.next_rand() as usize) % free_cells.len();
            Some(free_cells[idx])
        }
    }

    fn spawn_food(&mut self) {
        if let Some(cell) = self.random_free_cell() {
            self.food = cell;
        }
    }

    fn spawn_bonus_food(&mut self) {
        if let Some(cell) = self.random_free_cell() {
            self.bonus_food = Some(BonusFood {
                pos: cell,
                ticks_remaining: 32,
                points: 50 * self.config.speed_level as u32,
            });
        }
    }

    pub fn render_ascii(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "SCORE: {:04}  HI: {:04}  MODE: {}  SPD: {}  STATUS: {:?}\n",
            self.score,
            self.high_score,
            self.config.mode.label(),
            self.config.speed_level,
            self.status
        ));
        out.push('+');
        for _ in 0..self.config.width {
            out.push('-');
        }
        out.push_str("+\n");

        for y in 0..self.config.height {
            out.push('|');
            for x in 0..self.config.width {
                let p = Point::new(x, y);
                let ch = if self.snake.front() == Some(&p) {
                    '@'
                } else if self.snake.iter().skip(1).any(|&s| s == p) {
                    'o'
                } else if self.food == p {
                    '*'
                } else if self.bonus_food.map(|b| b.pos == p).unwrap_or(false) {
                    '$'
                } else {
                    ' '
                };
                out.push(ch);
            }
            out.push_str("|\n");
        }

        out.push('+');
        for _ in 0..self.config.width {
            out.push('-');
        }
        out.push('+');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snake_starts_and_moves_right() {
        let mut game = SnakeGame::with_seed(GameConfig::default(), 42);
        assert_eq!(game.status, GameStatus::Menu);
        game.start();
        assert_eq!(game.status, GameStatus::Playing);
        let initial_head = *game.snake.front().unwrap();
        let ev = game.tick();
        assert_eq!(ev, TickEvent::Moved);
        assert_eq!(
            *game.snake.front().unwrap(),
            Point::new(initial_head.x + 1, initial_head.y)
        );
    }

    #[test]
    fn prevents_immediate_180_reversal() {
        let mut game = SnakeGame::with_seed(GameConfig::default(), 42);
        game.start();
        assert!(!game.queue_direction(Direction::Left));
        assert!(game.queue_direction(Direction::Up));
        assert!(game.queue_direction(Direction::Left));
        assert_eq!(game.tick(), TickEvent::Moved);
        assert_eq!(game.direction, Direction::Up);
        assert_eq!(game.tick(), TickEvent::Moved);
        assert_eq!(game.direction, Direction::Left);
    }

    #[test]
    fn classic_wall_collision_triggers_game_over() {
        let cfg = GameConfig {
            width: 10,
            height: 10,
            mode: GameMode::ClassicWalls,
            speed_level: 3,
        };
        let mut game = SnakeGame::with_seed(cfg, 7);
        game.start();
        for _ in 0..10 {
            if game.tick() == TickEvent::GameOver {
                break;
            }
        }
        assert_eq!(game.status, GameStatus::GameOver);
    }

    #[test]
    fn wrap_around_mode_wraps_edges() {
        let cfg = GameConfig {
            width: 10,
            height: 10,
            mode: GameMode::WrapAround,
            speed_level: 3,
        };
        let mut game = SnakeGame::with_seed(cfg, 7);
        game.start();
        for _ in 0..12 {
            assert_ne!(game.tick(), TickEvent::GameOver);
        }
        assert_eq!(game.status, GameStatus::Playing);
    }

    #[test]
    fn eating_food_grows_snake_and_increases_score() {
        let mut game = SnakeGame::with_seed(GameConfig::default(), 123);
        game.start();
        let head = *game.snake.front().unwrap();
        game.food = Point::new(head.x + 1, head.y);
        let prev_len = game.snake.len();
        let ev = game.tick();
        assert_eq!(ev, TickEvent::AteFood);
        assert_eq!(game.snake.len(), prev_len + 1);
        assert_eq!(game.score, 30);
        assert_eq!(game.high_score, 30);
    }
}
