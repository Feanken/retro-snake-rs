pub mod game;
pub mod theme;

pub use game::{
    BonusFood, Direction, GameConfig, GameMode, GameStatus, MazePreset, Point, SnakeGame, TickEvent,
};
pub use theme::{RetroTheme, ThemeId};
