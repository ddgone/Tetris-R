//! Tetris Game - 主程序入口

// 引入项目模块
mod core;
mod game;
mod system;

use crate::game::Game;
use macroquad::prelude::next_frame;

/// 主函数 - 游戏入口点
#[macroquad::main("Tetris")]
async fn main() {
    // 初始化游戏
    let mut game = Game::new();

    // 游戏主循环
    loop {
        // 处理用户输入
        game.handle_input();

        // 更新游戏逻辑
        game.update();

        // 渲染游戏画面
        game.render();

        // 刷新屏幕
        next_frame().await;
    }
}