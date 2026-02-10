//! 俄罗斯方块逻辑实现

use crate::core::{constants::*, types::*};
use macroquad::prelude::*;

/// 俄罗斯方块结构体
#[derive(Debug, Clone)]
pub struct Tetromino {
    /// 方块类型
    pub tetromino_type: TetrominoType,
    /// 当前旋转状态（索引）
    pub rotation: usize,
    /// 在棋盘上的X坐标
    pub x: isize,
    /// 在棋盘上的Y坐标
    pub y: isize,
}

impl Tetromino {
    /// 创建新的随机方块
    pub fn new_random() -> Self {
        let tetromino_types = [
            TetrominoType::I,
            TetrominoType::J,
            TetrominoType::L,
            TetrominoType::O,
            TetrominoType::S,
            TetrominoType::T,
            TetrominoType::Z,
        ];
        // 使用宏quad内置的随机函数
        let tetromino_type =
            tetromino_types[(get_time() * 1000.0) as usize % tetromino_types.len()];

        Self {
            tetromino_type,
            rotation: 0,
            x: (BOARD_WIDTH as isize - 4) / 2, // 居中放置
            y: 0,
        }
    }

    /// 获取当前旋转状态下的形状矩阵
    pub fn get_shape(&self) -> Vec<Vec<bool>> {
        let rotations = self.tetromino_type.get_rotations();
        rotations[self.rotation % rotations.len()].clone()
    }

    /// 旋转方块（顺时针）
    pub fn rotate(&mut self) {
        let rotations = self.tetromino_type.get_rotations();
        self.rotation = (self.rotation + 1) % rotations.len();
    }

    /// 向左移动
    pub fn move_left(&mut self) {
        self.x -= 1;
    }

    /// 向右移动
    pub fn move_right(&mut self) {
        self.x += 1;
    }

    /// 向下移动
    pub fn move_down(&mut self) {
        self.y += 1;
    }

    /// 获取方块的边界框
    pub fn get_bounds(&self) -> (isize, isize, isize, isize) {
        let shape = self.get_shape();
        let mut min_x = self.x;
        let mut max_x = self.x;
        let mut min_y = self.y;
        let mut max_y = self.y;

        for (row_idx, row) in shape.iter().enumerate() {
            for (col_idx, &filled) in row.iter().enumerate() {
                if filled {
                    let x = self.x + col_idx as isize;
                    let y = self.y + row_idx as isize;
                    min_x = min_x.min(x);
                    max_x = max_x.max(x);
                    min_y = min_y.min(y);
                    max_y = max_y.max(y);
                }
            }
        }

        (min_x, max_x, min_y, max_y)
    }
}