//! 游戏渲染系统

use crate::{
    core::{constants::*, types::*, Tetromino},
    game::Game,
};
use macroquad::prelude::*;

/// 游戏渲染器
#[derive(Debug)]
pub struct Renderer {
    /// 缓存的字体大小（如果需要的话）
    _font_cache: Option<u16>,
}

impl Renderer {
    /// 创建新的渲染器实例
    pub fn new() -> Self {
        Self {
            _font_cache: None,
        }
    }

    /// 渲染整个游戏画面
    pub fn render(&self, game: &Game) {
        clear_background(BLACK);

        // 绘制游戏区域标题
        draw_text("Tetris", 20.0, 30.0, 30.0, WHITE);

        // 绘制棋盘和方块
        self.render_board(game);
        
        // 绘制UI信息
        self.render_ui(game);
        
        // 绘制游戏状态信息
        self.render_game_state(game);
    }

    /// 渲染游戏棋盘
    fn render_board(&self, game: &Game) {
        // 绘制棋盘边界
        draw_rectangle_lines(
            BOARD_X - 2.0,
            BOARD_Y - 2.0,
            (BOARD_WIDTH as f32 * CELL_SIZE) + 4.0,
            (BOARD_HEIGHT as f32 * CELL_SIZE) + 4.0,
            2.0,
            GRAY,
        );

        // 绘制已固定的方块
        for row in 0..BOARD_HEIGHT {
            for col in 0..BOARD_WIDTH {
                let cell_color = game.board.cells[row][col];
                if cell_color != CellColor::Empty {
                    self.draw_cell(col, row, cell_color.to_color());
                }
            }
        }

        // 绘制当前活动方块
        if game.game_state != GameState::GameOver {
            self.render_active_tetromino(&game.current_tetromino);
        }
    }

    /// 渲染当前活动方块
    fn render_active_tetromino(&self, tetromino: &Tetromino) {
        let shape = tetromino.get_shape();
        let color = tetromino.tetromino_type.get_color().to_color();

        for (row_idx, row) in shape.iter().enumerate() {
            for (col_idx, &filled) in row.iter().enumerate() {
                if filled {
                    let x = tetromino.x + col_idx as isize;
                    let y = tetromino.y + row_idx as isize;

                    if x >= 0 && x < BOARD_WIDTH as isize && y >= 0 && y < BOARD_HEIGHT as isize {
                        self.draw_cell(x as usize, y as usize, color);
                    }
                }
            }
        }
    }

    /// 绘制单个格子
    fn draw_cell(&self, col: usize, row: usize, color: Color) {
        draw_rectangle(
            BOARD_X + col as f32 * CELL_SIZE,
            BOARD_Y + row as f32 * CELL_SIZE,
            CELL_SIZE - 1.0,
            CELL_SIZE - 1.0,
            color,
        );
    }

    /// 渲染UI信息面板
    fn render_ui(&self, game: &Game) {
        let info_x = BOARD_X + BOARD_WIDTH as f32 * CELL_SIZE + INFO_PANEL_X_OFFSET;
        let mut info_y = BOARD_Y;

        // 绘制游戏统计信息
        draw_text(
            &format!("Score: {}", game.score),
            info_x,
            info_y,
            20.0,
            WHITE,
        );
        info_y += 30.0;
        draw_text(
            &format!("Level: {}", game.level),
            info_x,
            info_y,
            20.0,
            WHITE,
        );
        info_y += 30.0;
        draw_text(
            &format!("Lines: {}", game.lines_cleared),
            info_x,
            info_y,
            20.0,
            WHITE,
        );
        info_y += 50.0;

        // 绘制下一个方块预览
        draw_text("Next:", info_x, info_y, 20.0, WHITE);
        info_y += 30.0;
        self.render_next_tetromino_preview(&game.next_tetromino, info_x, info_y);

        // 绘制控制说明
        info_y += 100.0;
        self.render_controls(info_x, info_y);
    }

    /// 渲染下一个方块预览
    fn render_next_tetromino_preview(&self, tetromino: &Tetromino, x: f32, y: f32) {
        let next_shape = tetromino.get_shape();
        let next_color = tetromino.tetromino_type.get_color().to_color();
        let preview_scale = CELL_SIZE * 0.8;

        for (row_idx, row) in next_shape.iter().enumerate() {
            for (col_idx, &filled) in row.iter().enumerate() {
                if filled {
                    draw_rectangle(
                        x + col_idx as f32 * preview_scale,
                        y + row_idx as f32 * preview_scale,
                        preview_scale - 1.0,
                        preview_scale - 1.0,
                        next_color,
                    );
                }
            }
        }
    }

    /// 渲染控制说明
    fn render_controls(&self, x: f32, y: f32) {
        let mut current_y = y;
        draw_text("Controls:", x, current_y, 18.0, GRAY);
        current_y += 25.0;
        draw_text("A/Left : Move Left", x, current_y, 16.0, GRAY);
        current_y += 20.0;
        draw_text("D/Right : Move Right", x, current_y, 16.0, GRAY);
        current_y += 20.0;
        draw_text("S/Down : Soft Drop", x, current_y, 16.0, GRAY);
        current_y += 20.0;
        draw_text("W/Up : Rotate", x, current_y, 16.0, GRAY);
        current_y += 20.0;
        draw_text("Space : Hard Drop", x, current_y, 16.0, GRAY);
        current_y += 20.0;
        draw_text("P : Pause", x, current_y, 16.0, GRAY);
    }

    /// 渲染游戏状态信息
    fn render_game_state(&self, game: &Game) {
        match game.game_state {
            GameState::Paused => {
                draw_text("Game Paused", BOARD_X + 80.0, BOARD_Y + 200.0, 40.0, YELLOW);
                draw_text(
                    "Press P to Continue",
                    BOARD_X + 60.0,
                    BOARD_Y + 250.0,
                    25.0,
                    WHITE,
                );
            }
            GameState::GameOver => {
                draw_text("Game Over!", BOARD_X + 80.0, BOARD_Y + 200.0, 40.0, RED);
                draw_text(
                    &format!("Final Score: {}", game.score),
                    BOARD_X + 60.0,
                    BOARD_Y + 250.0,
                    25.0,
                    WHITE,
                );
                draw_text(
                    "Press SPACE to Restart",
                    BOARD_X + 30.0,
                    BOARD_Y + 300.0,
                    25.0,
                    WHITE,
                );
            }
            GameState::Playing => {}
        }
    }
}