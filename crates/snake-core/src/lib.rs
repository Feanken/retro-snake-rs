pub mod game;
pub mod theme;

pub use game::{
    Achievement, BonusFood, Direction, GameConfig, GameMode, GameStatus, MazePreset, Point,
    SnakeGame, TickEvent,
};
pub use theme::{RetroTheme, ThemeId};
