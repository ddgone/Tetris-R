//! 核心类型定义

use macroquad::prelude::*;

/// 游戏状态枚举
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GameState {
    /// 正在游戏中
    Playing,
    /// 游戏暂停
    Paused,
    /// 游戏结束
    GameOver,
}

/// 方块颜色枚举
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CellColor {
    /// 空格子
    Empty,
    /// 青色 (I型方块)
    Cyan,
    /// 蓝色 (J型方块)
    Blue,
    /// 橙色 (L型方块)
    Orange,
    /// 黄色 (O型方块)
    Yellow,
    /// 绿色 (S型方块)
    Green,
    /// 紫色 (T型方块)
    Purple,
    /// 红色 (Z型方块)
    Red,
}

impl CellColor {
    /// 将颜色转换为Macroquad的颜色值
    pub fn to_color(self) -> Color {
        match self {
            CellColor::Empty => BLACK,
            CellColor::Cyan => Color::from_rgba(0, 255, 255, 255),
            CellColor::Blue => Color::from_rgba(0, 0, 255, 255),
            CellColor::Orange => Color::from_rgba(255, 165, 0, 255),
            CellColor::Yellow => Color::from_rgba(255, 255, 0, 255),
            CellColor::Green => Color::from_rgba(0, 255, 0, 255),
            CellColor::Purple => Color::from_rgba(128, 0, 128, 255),
            CellColor::Red => Color::from_rgba(255, 0, 0, 255),
        }
    }
}

/// 俄罗斯方块类型枚举
#[derive(Debug, Clone, Copy)]
pub enum TetrominoType {
    /// I型方块
    I,
    /// J型方块
    J,
    /// L型方块
    L,
    /// O型方块
    O,
    /// S型方块
    S,
    /// T型方块
    T,
    /// Z型方块
    Z,
}

impl TetrominoType {
    /// 获取该类型方块的所有旋转形态
    pub fn get_rotations(&self) -> Vec<Vec<Vec<bool>>> {
        match self {
            TetrominoType::I => vec![
                vec![
                    vec![false, false, false, false],
                    vec![true, true, true, true],
                    vec![false, false, false, false],
                    vec![false, false, false, false],
                ],
                vec![
                    vec![false, false, true, false],
                    vec![false, false, true, false],
                    vec![false, false, true, false],
                    vec![false, false, true, false],
                ],
            ],
            TetrominoType::O => vec![vec![vec![true, true], vec![true, true]]],
            TetrominoType::T => vec![
                vec![
                    vec![false, true, false],
                    vec![true, true, true],
                    vec![false, false, false],
                ],
                vec![
                    vec![false, true, false],
                    vec![false, true, true],
                    vec![false, true, false],
                ],
                vec![
                    vec![false, false, false],
                    vec![true, true, true],
                    vec![false, true, false],
                ],
                vec![
                    vec![false, true, false],
                    vec![true, true, false],
                    vec![false, true, false],
                ],
            ],
            TetrominoType::S => vec![
                vec![
                    vec![false, true, true],
                    vec![true, true, false],
                    vec![false, false, false],
                ],
                vec![
                    vec![false, true, false],
                    vec![false, true, true],
                    vec![false, false, true],
                ],
            ],
            TetrominoType::Z => vec![
                vec![
                    vec![true, true, false],
                    vec![false, true, true],
                    vec![false, false, false],
                ],
                vec![
                    vec![false, false, true],
                    vec![false, true, true],
                    vec![false, true, false],
                ],
            ],
            TetrominoType::J => vec![
                vec![
                    vec![true, false, false],
                    vec![true, true, true],
                    vec![false, false, false],
                ],
                vec![
                    vec![false, true, true],
                    vec![false, true, false],
                    vec![false, true, false],
                ],
                vec![
                    vec![false, false, false],
                    vec![true, true, true],
                    vec![false, false, true],
                ],
                vec![
                    vec![false, true, false],
                    vec![false, true, false],
                    vec![true, true, false],
                ],
            ],
            TetrominoType::L => vec![
                vec![
                    vec![false, false, true],
                    vec![true, true, true],
                    vec![false, false, false],
                ],
                vec![
                    vec![false, true, false],
                    vec![false, true, false],
                    vec![false, true, true],
                ],
                vec![
                    vec![false, false, false],
                    vec![true, true, true],
                    vec![true, false, false],
                ],
                vec![
                    vec![true, true, false],
                    vec![false, true, false],
                    vec![false, true, false],
                ],
            ],
        }
    }

    /// 获取对应的颜色
    pub fn get_color(&self) -> CellColor {
        match self {
            TetrominoType::I => CellColor::Cyan,
            TetrominoType::J => CellColor::Blue,
            TetrominoType::L => CellColor::Orange,
            TetrominoType::O => CellColor::Yellow,
            TetrominoType::S => CellColor::Green,
            TetrominoType::T => CellColor::Purple,
            TetrominoType::Z => CellColor::Red,
        }
    }
}