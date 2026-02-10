//! 游戏棋盘逻辑

use crate::core::{constants::*, types::*, Tetromino};

/// 游戏棋盘结构体
#[derive(Debug)]
pub struct Board {
    /// 棋盘格子状态
    pub cells: [[CellColor; BOARD_WIDTH]; BOARD_HEIGHT],
}

impl Board {
    /// 创建新的空棋盘
    pub fn new() -> Self {
        Self {
            cells: [[CellColor::Empty; BOARD_WIDTH]; BOARD_HEIGHT],
        }
    }

    /// 检查指定位置是否为空
    pub fn is_empty(&self, x: isize, y: isize) -> bool {
        if x < 0 || x >= BOARD_WIDTH as isize || y < 0 || y >= BOARD_HEIGHT as isize {
            return false;
        }
        self.cells[y as usize][x as usize] == CellColor::Empty
    }

    /// 检查方块是否可以放置在当前位置
    pub fn can_place(&self, tetromino: &Tetromino) -> bool {
        let shape = tetromino.get_shape();
        for (row_idx, row) in shape.iter().enumerate() {
            for (col_idx, &filled) in row.iter().enumerate() {
                if filled {
                    let x = tetromino.x + col_idx as isize;
                    let y = tetromino.y + row_idx as isize;
                    
                    // 检查边界
                    if x < 0 || x >= BOARD_WIDTH as isize || y >= BOARD_HEIGHT as isize {
                        return false;
                    }
                    
                    // 检查是否与已有方块重叠
                    if y >= 0 && !self.is_empty(x, y) {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// 将方块固定到棋盘上
    pub fn place_tetromino(&mut self, tetromino: &Tetromino) {
        let shape = tetromino.get_shape();
        let color = tetromino.tetromino_type.get_color();

        for (row_idx, row) in shape.iter().enumerate() {
            for (col_idx, &filled) in row.iter().enumerate() {
                if filled {
                    let x = tetromino.x + col_idx as isize;
                    let y = tetromino.y + row_idx as isize;
                    if x >= 0 && x < BOARD_WIDTH as isize && y >= 0 && y < BOARD_HEIGHT as isize {
                        self.cells[y as usize][x as usize] = color;
                    }
                }
            }
        }
    }

    /// 检查并清除完整的行
    pub fn clear_lines(&mut self) -> usize {
        let mut lines_cleared = 0;
        let mut write_row = BOARD_HEIGHT - 1;

        // 从底部向上检查每一行
        for read_row in (0..BOARD_HEIGHT).rev() {
            // 检查当前行是否已满
            let is_full = self.cells[read_row]
                .iter()
                .all(|&cell| cell != CellColor::Empty);

            if is_full {
                lines_cleared += 1;
            } else {
                // 如果不是满行，则复制到写入位置
                if write_row != read_row {
                    self.cells[write_row] = self.cells[read_row];
                }
                if write_row > 0 {
                    write_row -= 1;
                }
            }
        }

        // 清除顶部的新行
        for row in 0..lines_cleared {
            self.cells[row] = [CellColor::Empty; BOARD_WIDTH];
        }

        lines_cleared
    }

    /// 检查游戏是否结束（顶部被填满）
    pub fn is_game_over(&self) -> bool {
        // 检查顶部几行是否有方块
        for row in 0..2 {
            for col in 0..BOARD_WIDTH {
                if self.cells[row][col] != CellColor::Empty {
                    return true;
                }
            }
        }
        false
    }

    /// 获取指定行的状态
    pub fn get_row(&self, row: usize) -> &[CellColor; BOARD_WIDTH] {
        &self.cells[row]
    }

    /// 获取整个棋盘的副本
    pub fn get_cells(&self) -> [[CellColor; BOARD_WIDTH]; BOARD_HEIGHT] {
        self.cells
    }
}