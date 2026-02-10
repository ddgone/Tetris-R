//! 主游戏逻辑实现

use crate::{
    core::{constants::*, types::*, Tetromino},
    game::Board,
    system::Renderer,
};
use macroquad::prelude::*;

/// 游戏结构体
#[derive(Debug)]
pub struct Game {
    /// 游戏棋盘
    pub board: Board,
    /// 当前方块
    pub current_tetromino: Tetromino,
    /// 下一个方块
    pub next_tetromino: Tetromino,
    /// 得分
    pub score: u32,
    /// 等级
    pub level: u32,
    /// 已消除的行数
    pub lines_cleared: u32,
    /// 游戏状态
    pub game_state: GameState,
    /// 上次自动下落时间
    last_move_time: f64,
    /// 下落速度
    fall_speed: f64,
    /// 渲染器
    renderer: Renderer,
}

impl Game {
    /// 创建新的游戏实例
    pub fn new() -> Self {
        let mut game = Self {
            board: Board::new(),
            current_tetromino: Tetromino::new_random(),
            next_tetromino: Tetromino::new_random(),
            score: 0,
            level: 1,
            lines_cleared: 0,
            game_state: GameState::Playing,
            last_move_time: get_time(),
            fall_speed: MOVE_DELAY,
            renderer: Renderer::new(),
        };

        // 确保第一个方块可以放置
        while !game.board.can_place(&game.current_tetromino) {
            game.current_tetromino = Tetromino::new_random();
        }

        game
    }

    /// 更新游戏逻辑
    pub fn update(&mut self) {
        if self.game_state != GameState::Playing {
            return;
        }

        let current_time = get_time();

        // 自动下落方块
        if current_time - self.last_move_time > self.fall_speed {
            self.move_current_tetromino_down();
            self.last_move_time = current_time;
        }
    }

    /// 处理用户输入
    pub fn handle_input(&mut self) {
        match self.game_state {
            GameState::GameOver => {
                // 游戏结束后按空格键重新开始
                if is_key_pressed(KeyCode::Space) {
                    self.reset();
                }
                return;
            }
            GameState::Paused => {
                // 暂停状态下按P键继续游戏
                if is_key_pressed(KeyCode::P) {
                    self.game_state = GameState::Playing;
                }
                return;
            }
            GameState::Playing => {
                // 处理暂停
                if is_key_pressed(KeyCode::P) {
                    self.game_state = GameState::Paused;
                    return;
                }

                // 处理方块移动
                // 左移
                if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
                    let mut new_pos = self.current_tetromino.clone();
                    new_pos.move_left();
                    if self.board.can_place(&new_pos) {
                        self.current_tetromino = new_pos;
                    }
                }
                // 右移
                else if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
                    let mut new_pos = self.current_tetromino.clone();
                    new_pos.move_right();
                    if self.board.can_place(&new_pos) {
                        self.current_tetromino = new_pos;
                    }
                }
                // 下移（软降）
                else if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
                    self.move_current_tetromino_down();
                }
                // 旋转
                else if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
                    let mut rotated = self.current_tetromino.clone();
                    rotated.rotate();
                    if self.board.can_place(&rotated) {
                        self.current_tetromino = rotated;
                    }
                }
                // 硬降（直接落到最底部）
                else if is_key_pressed(KeyCode::Space) {
                    while self.board.can_place(&{
                        let mut temp = self.current_tetromino.clone();
                        temp.move_down();
                        temp
                    }) {
                        self.current_tetromino.move_down();
                    }
                    self.lock_tetromino();
                }
            }
        }
    }

    /// 移动当前方块向下
    pub fn move_current_tetromino_down(&mut self) {
        let mut new_pos = self.current_tetromino.clone();
        new_pos.move_down();

        if self.board.can_place(&new_pos) {
            self.current_tetromino = new_pos;
        } else {
            self.lock_tetromino();
        }
    }

    /// 锁定当前方块并生成新方块
    pub fn lock_tetromino(&mut self) {
        // 将方块固定到棋盘上
        self.board.place_tetromino(&self.current_tetromino);

        // 清除完整的行并计算得分
        let lines = self.board.clear_lines();
        if lines > 0 {
            self.lines_cleared += lines as u32;
            // 根据消除的行数计算得分
            let points = LINE_CLEAR_POINTS[lines.min(4)];
            self.score += points * self.level;

            // 每消除10行提升一个等级
            self.level = (self.lines_cleared / LINES_PER_LEVEL) + 1;

            // 提高速度
            self.fall_speed = (MOVE_DELAY * SPEED_DECREMENT_FACTOR.powi((self.level - 1) as i32))
                .max(MIN_FALL_SPEED);
        }

        // 生成新方块
        self.current_tetromino = self.next_tetromino.clone();
        self.next_tetromino = Tetromino::new_random();

        // 检查游戏是否结束
        if !self.board.can_place(&self.current_tetromino) {
            self.game_state = GameState::GameOver;
        }
    }

    /// 重置游戏
    pub fn reset(&mut self) {
        *self = Game::new();
    }

    /// 暂停/继续游戏
    pub fn toggle_pause(&mut self) {
        if self.game_state == GameState::Playing {
            self.game_state = GameState::Paused;
        } else if self.game_state == GameState::Paused {
            self.game_state = GameState::Playing;
        }
    }

    /// 获取游戏统计信息
    pub fn get_stats(&self) -> GameStats {
        GameStats {
            score: self.score,
            level: self.level,
            lines_cleared: self.lines_cleared,
        }
    }

    /// 渲染游戏画面
    pub fn render(&self) {
        self.renderer.render(self);
    }
}

/// 游戏统计信息
#[derive(Debug, Clone)]
pub struct GameStats {
    /// 得分
    pub score: u32,
    /// 等级
    pub level: u32,
    /// 已消除的行数
    pub lines_cleared: u32,
}