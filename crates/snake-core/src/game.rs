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
pub enum PowerUpKind {
    Shield,
    SlowMo,
    DoubleScore,
}

impl PowerUpKind {
    pub const ALL: [PowerUpKind; 3] = [
        PowerUpKind::Shield,
        PowerUpKind::SlowMo,
        PowerUpKind::DoubleScore,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PowerUpKind::Shield => "SHIELD",
            PowerUpKind::SlowMo => "SLOW-MO",
            PowerUpKind::DoubleScore => "2X SCORE",
        }
    }

    pub fn short_tag(self) -> &'static str {
        match self {
            PowerUpKind::Shield => "S",
            PowerUpKind::SlowMo => "T",
            PowerUpKind::DoubleScore => "2",
        }
    }

    pub fn ascii_char(self) -> char {
        match self {
            PowerUpKind::Shield => 'S',
            PowerUpKind::SlowMo => 'T',
            PowerUpKind::DoubleScore => 'D',
        }
    }

    pub fn duration_ticks(self) -> u32 {
        match self {
            PowerUpKind::Shield => 0,
            PowerUpKind::SlowMo => 30,
            PowerUpKind::DoubleScore => 35,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PowerUpItem {
    pub pos: Point,
    pub kind: PowerUpKind,
    pub ticks_remaining: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivePowerUp {
    pub kind: PowerUpKind,
    pub ticks_remaining: u32,
    pub max_ticks: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TickEvent {
    Moved,
    AteFood,
    AteBonusFood,
    AtePowerUp(PowerUpKind),
    ShieldSaved,
    GameOver,
    Ignored,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BonusFood {
    pub pos: Point,
    pub ticks_remaining: u32,
    pub points: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MazePreset {
    #[default]
    None,
    Box,
    Tunnel,
    Pillars,
}

impl MazePreset {
    pub fn next(self) -> Self {
        match self {
            MazePreset::None => MazePreset::Box,
            MazePreset::Box => MazePreset::Tunnel,
            MazePreset::Tunnel => MazePreset::Pillars,
            MazePreset::Pillars => MazePreset::None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            MazePreset::None => "Open",
            MazePreset::Box => "Box",
            MazePreset::Tunnel => "Tunnel",
            MazePreset::Pillars => "Pillars",
        }
    }

    pub fn generate(self, width: i32, height: i32) -> Vec<Point> {
        let mut pts = Vec::new();
        let cx = width / 2;
        let cy = height / 2;

        match self {
            MazePreset::None => {}
            MazePreset::Box => {
                for x in 0..width {
                    if (x - cx).abs() > 2 {
                        pts.push(Point::new(x, 0));
                        pts.push(Point::new(x, height - 1));
                    }
                }
                for y in 1..(height - 1) {
                    if (y - cy).abs() > 1 {
                        pts.push(Point::new(0, y));
                        pts.push(Point::new(width - 1, y));
                    }
                }
            }
            MazePreset::Tunnel => {
                let y_top = 3.min(cy - 2).max(1);
                let y_bot = (height - 4).max(cy + 2).min(height - 2);
                for x in 3..(width - 3) {
                    pts.push(Point::new(x, y_top));
                    pts.push(Point::new(x, y_bot));
                }
            }
            MazePreset::Pillars => {
                let x_left = (width / 4).max(2);
                let x_right = (width - 1 - width / 4).min(width - 3);
                let y_top = (height / 4).max(2);
                let y_bot = (height - 1 - height / 4).min(height - 3);
                for &(px, py) in &[
                    (x_left, y_top),
                    (x_right, y_top),
                    (x_left, y_bot),
                    (x_right, y_bot),
                ] {
                    pts.push(Point::new(px, py));
                    if px + 1 < width - 1 {
                        pts.push(Point::new(px + 1, py));
                    }
                }
            }
        }
        pts
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameConfig {
    pub width: i32,
    pub height: i32,
    pub mode: GameMode,
    pub speed_level: u8,
    #[serde(default)]
    pub maze: MazePreset,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            width: 20,
            height: 16,
            mode: GameMode::ClassicWalls,
            speed_level: 3,
            maze: MazePreset::None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Achievement {
    FirstBite,
    ComboMaster,
    BonusHunter,
    CenturyClub,
    SpeedDemon,
    LongBoi,
    PowerCollector,
    ShieldSurvivor,
}

impl Achievement {
    pub const ALL: [Achievement; 8] = [
        Achievement::FirstBite,
        Achievement::ComboMaster,
        Achievement::BonusHunter,
        Achievement::CenturyClub,
        Achievement::SpeedDemon,
        Achievement::LongBoi,
        Achievement::PowerCollector,
        Achievement::ShieldSurvivor,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Achievement::FirstBite => "FIRST BITE!",
            Achievement::ComboMaster => "4X COMBO MASTER!",
            Achievement::BonusHunter => "BONUS HUNTER!",
            Achievement::CenturyClub => "100+ SCORE CLUB!",
            Achievement::SpeedDemon => "SPEED 5 DEMON!",
            Achievement::LongBoi => "LENGTH 15+!",
            Achievement::PowerCollector => "POWER-UP COLLECTOR!",
            Achievement::ShieldSurvivor => "CLOSE CALL SAVED!",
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
    #[serde(default)]
    pub power_up: Option<PowerUpItem>,
    #[serde(default)]
    pub active_power_up: Option<ActivePowerUp>,
    #[serde(default)]
    pub shield_charges: u8,
    #[serde(default)]
    pub power_ups_collected: u32,
    #[serde(default)]
    pub obstacles: Vec<Point>,
    pub score: u32,
    pub high_score: u32,
    pub ticks: u64,
    pub foods_eaten: u32,
    #[serde(default)]
    pub combo: u32,
    #[serde(default)]
    pub combo_ticks_remaining: u32,
    #[serde(default)]
    pub last_points_earned: u32,
    #[serde(default)]
    pub unlocked_achievements: Vec<Achievement>,
    #[serde(skip)]
    pub recent_unlock: Option<Achievement>,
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
            power_up: None,
            active_power_up: None,
            shield_charges: 0,
            power_ups_collected: 0,
            obstacles: Vec::new(),
            score: 0,
            high_score: 0,
            ticks: 0,
            foods_eaten: 0,
            combo: 0,
            combo_ticks_remaining: 0,
            last_points_earned: 0,
            unlocked_achievements: Vec::new(),
            recent_unlock: None,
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
        self.obstacles = self
            .config
            .maze
            .generate(self.config.width, self.config.height);
        self.bonus_food = None;
        self.power_up = None;
        self.active_power_up = None;
        self.shield_charges = 0;
        self.power_ups_collected = 0;
        self.score = 0;
        self.ticks = 0;
        self.foods_eaten = 0;
        self.combo = 0;
        self.combo_ticks_remaining = 0;
        self.last_points_earned = 0;
        self.recent_unlock = None;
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

    pub fn set_maze(&mut self, maze: MazePreset) {
        self.config.maze = maze;
        if self.status != GameStatus::Playing {
            self.reset_board();
        }
    }

    pub fn valid_directions(&self) -> Vec<Direction> {
        let Some(head) = self.snake.front().copied() else {
            return Vec::new();
        };
        let planned = self.input_queue.back().copied().unwrap_or(self.direction);
        let candidates = [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ];
        candidates
            .into_iter()
            .filter(|&dir| {
                if dir == planned.opposite() {
                    return false;
                }
                let (dx, dy) = dir.delta();
                let mut nx = head.x + dx;
                let mut ny = head.y + dy;
                match self.config.mode {
                    GameMode::ClassicWalls => {
                        if nx < 0 || nx >= self.config.width || ny < 0 || ny >= self.config.height {
                            return false;
                        }
                    }
                    GameMode::WrapAround => {
                        nx = nx.rem_euclid(self.config.width);
                        ny = ny.rem_euclid(self.config.height);
                    }
                }
                let p = Point::new(nx, ny);
                if self.obstacles.contains(&p) {
                    return false;
                }
                let check_len = self.snake.len().saturating_sub(1);
                !self.snake.iter().take(check_len).any(|&s| s == p)
            })
            .collect()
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

    pub fn is_double_score_active(&self) -> bool {
        matches!(
            self.active_power_up,
            Some(ActivePowerUp {
                kind: PowerUpKind::DoubleScore,
                ticks_remaining,
                ..
            }) if ticks_remaining > 0
        )
    }

    pub fn is_slow_mo_active(&self) -> bool {
        matches!(
            self.active_power_up,
            Some(ActivePowerUp {
                kind: PowerUpKind::SlowMo,
                ticks_remaining,
                ..
            }) if ticks_remaining > 0
        )
    }

    pub fn score_multiplier(&self) -> u32 {
        if self.is_double_score_active() {
            2
        } else {
            1
        }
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
        let mut interval = (base - speed_up).max(0.055);
        if self.is_slow_mo_active() {
            interval = (interval * 1.45).min(0.36);
        }
        interval
    }

    fn resolve_next_head(&self, head: Point, dir: Direction) -> Option<Point> {
        let (dx, dy) = dir.delta();
        let mut nx = head.x + dx;
        let mut ny = head.y + dy;

        match self.config.mode {
            GameMode::ClassicWalls => {
                if nx < 0 || nx >= self.config.width || ny < 0 || ny >= self.config.height {
                    return None;
                }
            }
            GameMode::WrapAround => {
                nx = nx.rem_euclid(self.config.width);
                ny = ny.rem_euclid(self.config.height);
            }
        }

        let next = Point::new(nx, ny);
        if self.obstacles.contains(&next) {
            return None;
        }
        Some(next)
    }

    fn try_shield_save(&mut self, head: Point) -> TickEvent {
        if self.shield_charges == 0 {
            self.status = GameStatus::GameOver;
            return TickEvent::GameOver;
        }

        self.shield_charges -= 1;
        self.input_queue.clear();
        self.ticks += 1;
        self.recent_unlock = None;
        self.last_points_earned = 0;

        if let Some(&safe_dir) = self.valid_directions().first() {
            self.direction = safe_dir;
            if let Some(safe_head) = self.resolve_next_head(head, safe_dir) {
                self.snake.push_front(safe_head);
                if safe_head == self.food {
                    self.spawn_food();
                } else {
                    self.snake.pop_back();
                }
            }
        }

        self.unlock_achievement(Achievement::ShieldSurvivor);
        TickEvent::ShieldSaved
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

        let Some(next_head) = self.resolve_next_head(head, self.direction) else {
            return self.try_shield_save(head);
        };

        let will_eat_food = next_head == self.food;
        let will_eat_bonus = self.bonus_food.map(|b| b.pos == next_head).unwrap_or(false);
        let will_eat_power_up = self.power_up.map(|p| p.pos == next_head).unwrap_or(false);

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
            return self.try_shield_save(head);
        }

        self.snake.push_front(next_head);
        self.ticks += 1;
        self.recent_unlock = None;
        self.last_points_earned = 0;

        if self.combo_ticks_remaining > 0 {
            self.combo_ticks_remaining -= 1;
            if self.combo_ticks_remaining == 0 {
                self.combo = 0;
            }
        }

        let mult = self.score_multiplier();
        if let Some(mut active) = self.active_power_up {
            if active.ticks_remaining <= 1 {
                self.active_power_up = None;
            } else {
                active.ticks_remaining -= 1;
                self.active_power_up = Some(active);
            }
        }

        if let Some(mut item) = self.power_up {
            if will_eat_power_up {
                self.snake.pop_back();
                self.power_up = None;
                self.power_ups_collected += 1;
                match item.kind {
                    PowerUpKind::Shield => {
                        self.shield_charges = (self.shield_charges + 1).min(2);
                    }
                    PowerUpKind::SlowMo | PowerUpKind::DoubleScore => {
                        let dur = item.kind.duration_ticks();
                        self.active_power_up = Some(ActivePowerUp {
                            kind: item.kind,
                            ticks_remaining: dur,
                            max_ticks: dur,
                        });
                    }
                }
                self.unlock_achievement(Achievement::PowerCollector);
                return TickEvent::AtePowerUp(item.kind);
            } else if item.ticks_remaining <= 1 {
                self.power_up = None;
            } else {
                item.ticks_remaining -= 1;
                self.power_up = Some(item);
            }
        }

        if let Some(mut bonus) = self.bonus_food {
            if will_eat_bonus {
                let bonus_pts = bonus.points * mult;
                self.score += bonus_pts;
                self.last_points_earned = bonus_pts;
                if self.score > self.high_score {
                    self.high_score = self.score;
                }
                self.bonus_food = None;
                self.unlock_achievement(Achievement::BonusHunter);
                self.check_score_and_length_achievements();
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
            self.combo = if self.combo_ticks_remaining > 0 {
                (self.combo + 1).min(4)
            } else {
                1
            };
            self.combo_ticks_remaining = 24;
            let pts = 10 * self.config.speed_level as u32 * self.combo * mult;
            self.score += pts;
            self.last_points_earned = pts;
            if self.score > self.high_score {
                self.high_score = self.score;
            }
            self.spawn_food();
            if self.foods_eaten % 5 == 0 && self.bonus_food.is_none() {
                self.spawn_bonus_food();
            }
            if self.foods_eaten % 7 == 0 && self.power_up.is_none() {
                self.spawn_power_up();
            }
            self.unlock_achievement(Achievement::FirstBite);
            if self.combo >= 4 {
                self.unlock_achievement(Achievement::ComboMaster);
            }
            if self.config.speed_level == 5 {
                self.unlock_achievement(Achievement::SpeedDemon);
            }
            self.check_score_and_length_achievements();
            TickEvent::AteFood
        } else {
            self.snake.pop_back();
            TickEvent::Moved
        }
    }

    fn unlock_achievement(&mut self, ach: Achievement) {
        if !self.unlocked_achievements.contains(&ach) {
            self.unlocked_achievements.push(ach);
            self.recent_unlock = Some(ach);
        }
    }

    fn check_score_and_length_achievements(&mut self) {
        if self.score >= 100 {
            self.unlock_achievement(Achievement::CenturyClub);
        }
        if self.snake.len() >= 15 {
            self.unlock_achievement(Achievement::LongBoi);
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
        let occupied = self.snake.len()
            + self.obstacles.len()
            + usize::from(self.bonus_food.is_some())
            + usize::from(self.power_up.is_some());
        if occupied >= total {
            return None;
        }

        let mut free_cells = Vec::with_capacity(total - occupied);
        for y in 0..self.config.height {
            for x in 0..self.config.width {
                let p = Point::new(x, y);
                let is_snake = self.snake.iter().any(|&s| s == p);
                let is_obstacle = self.obstacles.contains(&p);
                let is_food = p == self.food;
                let is_bonus = self.bonus_food.map(|b| b.pos == p).unwrap_or(false);
                let is_power = self.power_up.map(|u| u.pos == p).unwrap_or(false);
                if !is_snake && !is_obstacle && !is_food && !is_bonus && !is_power {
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

    fn spawn_power_up(&mut self) {
        if let Some(cell) = self.random_free_cell() {
            let idx = (self.next_rand() as usize) % PowerUpKind::ALL.len();
            let kind = PowerUpKind::ALL[idx];
            self.power_up = Some(PowerUpItem {
                pos: cell,
                kind,
                ticks_remaining: 40,
            });
        }
    }

    pub fn render_ascii(&self) -> String {
        let mut out = String::new();
        let mut pwr_info = String::new();
        if self.shield_charges > 0 {
            pwr_info.push_str(&format!("  SHD:{}", self.shield_charges));
        }
        if let Some(active) = self.active_power_up {
            pwr_info.push_str(&format!(
                "  PWR:{}({})",
                active.kind.label(),
                active.ticks_remaining
            ));
        }
        out.push_str(&format!(
            "SCORE: {:04}  HI: {:04}  MODE: {}  MAZE: {}  SPD: {}  STATUS: {:?}{}\n",
            self.score,
            self.high_score,
            self.config.mode.label(),
            self.config.maze.label(),
            self.config.speed_level,
            self.status,
            pwr_info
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
                } else if self.obstacles.contains(&p) {
                    '#'
                } else if self.food == p {
                    '*'
                } else if self.bonus_food.map(|b| b.pos == p).unwrap_or(false) {
                    '$'
                } else if let Some(pwr) = self.power_up.filter(|u| u.pos == p) {
                    pwr.kind.ascii_char()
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
            maze: MazePreset::None,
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
            maze: MazePreset::None,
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

    #[test]
    fn maze_obstacles_trigger_game_over_and_valid_directions_filters_them() {
        let cfg = GameConfig {
            maze: MazePreset::Tunnel,
            ..GameConfig::default()
        };
        let mut game = SnakeGame::with_seed(cfg, 99);
        assert!(!game.obstacles.is_empty());
        assert!(!game.obstacles.contains(&game.food));

        game.start();
        let head = *game.snake.front().unwrap();
        game.obstacles.push(Point::new(head.x + 1, head.y));
        let valid = game.valid_directions();
        assert!(!valid.contains(&Direction::Right));
        assert!(valid.contains(&Direction::Up));

        assert_eq!(game.tick(), TickEvent::GameOver);
        assert_eq!(game.status, GameStatus::GameOver);
    }

    #[test]
    fn combo_multiplier_and_achievements_unlock() {
        let mut game = SnakeGame::with_seed(GameConfig::default(), 55);
        game.start();
        for expected_combo in 1..=4u32 {
            let head = *game.snake.front().unwrap();
            game.food = Point::new(head.x + 1, head.y);
            assert_eq!(game.tick(), TickEvent::AteFood);
            assert_eq!(game.combo, expected_combo);
            assert_eq!(game.last_points_earned, 30 * expected_combo);
        }
        assert!(game.unlocked_achievements.contains(&Achievement::FirstBite));
        assert!(game
            .unlocked_achievements
            .contains(&Achievement::ComboMaster));
        assert!(game
            .unlocked_achievements
            .contains(&Achievement::CenturyClub));
    }

    #[test]
    fn all_maze_presets_keep_spawn_clear() {
        for maze in [
            MazePreset::None,
            MazePreset::Box,
            MazePreset::Tunnel,
            MazePreset::Pillars,
        ] {
            let cfg = GameConfig {
                maze,
                ..GameConfig::default()
            };
            let game = SnakeGame::with_seed(cfg, 11);
            for seg in &game.snake {
                assert!(!game.obstacles.contains(seg));
            }
            assert!(!game.obstacles.contains(&game.food));
        }
    }

    #[test]
    fn combo_expires_after_24_ticks() {
        let cfg = GameConfig {
            mode: GameMode::WrapAround,
            ..GameConfig::default()
        };
        let mut game = SnakeGame::with_seed(cfg, 77);
        game.start();
        let head = *game.snake.front().unwrap();
        game.food = Point::new(head.x + 1, head.y);
        assert_eq!(game.tick(), TickEvent::AteFood);
        assert_eq!(game.combo, 1);

        // Move food out of the way and tick 24 times.
        game.food = Point::new(0, 0);
        for _ in 0..24 {
            game.tick();
        }
        assert_eq!(game.combo, 0);
        assert_eq!(game.combo_ticks_remaining, 0);
    }

    #[test]
    fn double_score_power_up_doubles_food_points() {
        let mut game = SnakeGame::with_seed(GameConfig::default(), 101);
        game.start();
        let head = *game.snake.front().unwrap();
        game.power_up = Some(PowerUpItem {
            pos: Point::new(head.x + 1, head.y),
            kind: PowerUpKind::DoubleScore,
            ticks_remaining: 20,
        });
        assert_eq!(game.tick(), TickEvent::AtePowerUp(PowerUpKind::DoubleScore));
        assert!(game.is_double_score_active());
        assert_eq!(game.power_ups_collected, 1);
        assert!(game
            .unlocked_achievements
            .contains(&Achievement::PowerCollector));

        let head2 = *game.snake.front().unwrap();
        game.food = Point::new(head2.x + 1, head2.y);
        assert_eq!(game.tick(), TickEvent::AteFood);
        // Base 10 * speed 3 * combo 1 * 2x multiplier = 60
        assert_eq!(game.last_points_earned, 60);
        assert_eq!(game.score, 60);
    }

    #[test]
    fn slow_mo_power_up_increases_tick_interval_and_expires() {
        let cfg = GameConfig {
            mode: GameMode::WrapAround,
            ..GameConfig::default()
        };
        let mut game = SnakeGame::with_seed(cfg, 202);
        game.start();
        let normal_interval = game.tick_interval_secs();

        let head = *game.snake.front().unwrap();
        game.power_up = Some(PowerUpItem {
            pos: Point::new(head.x + 1, head.y),
            kind: PowerUpKind::SlowMo,
            ticks_remaining: 20,
        });
        assert_eq!(game.tick(), TickEvent::AtePowerUp(PowerUpKind::SlowMo));
        assert!(game.is_slow_mo_active());
        assert!(game.tick_interval_secs() > normal_interval);

        game.food = Point::new(0, 0);
        for _ in 0..PowerUpKind::SlowMo.duration_ticks() {
            game.tick();
        }
        assert!(!game.is_slow_mo_active());
    }

    #[test]
    fn shield_power_up_deflects_wall_collision_and_unlocks_achievement() {
        let cfg = GameConfig {
            width: 10,
            height: 10,
            mode: GameMode::ClassicWalls,
            speed_level: 3,
            maze: MazePreset::None,
        };
        let mut game = SnakeGame::with_seed(cfg, 303);
        game.start();
        let head = *game.snake.front().unwrap();
        game.power_up = Some(PowerUpItem {
            pos: Point::new(head.x + 1, head.y),
            kind: PowerUpKind::Shield,
            ticks_remaining: 20,
        });
        assert_eq!(game.tick(), TickEvent::AtePowerUp(PowerUpKind::Shield));
        assert_eq!(game.shield_charges, 1);

        // Drive right into the east wall; shield should deflect safely instead of GameOver.
        let mut saved = false;
        for _ in 0..10 {
            match game.tick() {
                TickEvent::ShieldSaved => {
                    saved = true;
                    break;
                }
                TickEvent::GameOver => panic!("expected shield save before game over"),
                _ => {}
            }
        }
        assert!(saved);
        assert_eq!(game.shield_charges, 0);
        assert_eq!(game.status, GameStatus::Playing);
        assert!(game
            .unlocked_achievements
            .contains(&Achievement::ShieldSurvivor));
    }

    #[test]
    fn power_up_spawns_on_seventh_food_and_renders_in_ascii() {
        let cfg = GameConfig {
            mode: GameMode::WrapAround,
            ..GameConfig::default()
        };
        let mut game = SnakeGame::with_seed(cfg, 404);
        game.start();
        for _ in 0..7 {
            let head = *game.snake.front().unwrap();
            let nx = (head.x + 1).rem_euclid(cfg.width);
            game.food = Point::new(nx, head.y);
            assert_eq!(game.tick(), TickEvent::AteFood);
        }
        let item = game
            .power_up
            .expect("expected power-up after 7th food eaten");
        let ascii = game.render_ascii();
        assert!(ascii.contains(item.kind.ascii_char()));
    }
}
