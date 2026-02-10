//! 游戏常量定义

/// 游戏棋盘宽度（格子数）
pub const BOARD_WIDTH: usize = 10;

/// 游戏棋盘高度（格子数）
pub const BOARD_HEIGHT: usize = 20;

/// 每个格子的像素大小
pub const CELL_SIZE: f32 = 30.0;

/// 方块自动下落的时间间隔（秒）
pub const MOVE_DELAY: f64 = 0.5;

/// 游戏区域左侧边距
pub const BOARD_X: f32 = 50.0;

/// 游戏区域顶部边距
pub const BOARD_Y: f32 = 60.0;

/// 信息面板左侧偏移量
pub const INFO_PANEL_X_OFFSET: f32 = 20.0;

/// 行消除得分表
pub const LINE_CLEAR_POINTS: [u32; 5] = [0, 100, 300, 500, 800];

/// 升级所需行数
pub const LINES_PER_LEVEL: u32 = 10;

/// 最小下落速度（秒）
pub const MIN_FALL_SPEED: f64 = 0.05;

/// 速度递减系数
pub const SPEED_DECREMENT_FACTOR: f64 = 0.9;