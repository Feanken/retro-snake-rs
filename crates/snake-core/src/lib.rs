pub mod game;
pub mod theme;

pub use game::{
    BonusFood, Direction, GameConfig, GameMode, GameStatus, Point, SnakeGame, TickEvent,
};
pub use theme::{RetroTheme, ThemeId};
