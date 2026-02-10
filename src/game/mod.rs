//! 游戏模块

pub mod board;
pub mod game;

// 重新导出主要组件
pub use board::Board;
pub use game::Game;