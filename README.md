# Tetris-R 🎮

A classic Tetris game implemented in Rust using the Macroquad game engine.

## 🎯 Features

- 🎮 Classic Tetris gameplay with smooth controls
- 🎨 Colorful tetromino blocks and clean interface
- ⚡ Progressive difficulty with increasing speed
- 📊 Real-time scoring and level system
- 🔧 Multiple control schemes (keyboard/gamepad-like)
- 🖼️ Clean, modular code architecture

## 🚀 Getting Started

### Prerequisites

- Rust 1.70 or higher
- Cargo package manager

### Installation

```bash
# Clone the repository
git clone https://github.com/yourusername/tetris-r.git
cd tetris-r

# Run the game
cargo run

# Or build for release
cargo build --release
```

## 🎮 Controls

| Key | Action |
|-----|--------|
| **A** or **←** | Move block left |
| **D** or **→** | Move block right |
| **S** or **↓** | Soft drop (accelerate falling) |
| **W** or **↑** | Rotate block clockwise |
| **Space** | Hard drop (instant placement) |
| **P** | Pause/Resume game |

## 🏗️ Project Structure

```
src/
├── core/                 # Core game components
│   ├── constants.rs     # Game constants and configuration
│   ├── tetromino.rs     # Tetromino logic and shapes
│   └── types.rs         # Enum and type definitions
├── game/                # Game logic
│   ├── board.rs         # Game board implementation
│   └── mod.rs           # Main game logic
├── system/              # System components
│   ├── input_handler.rs # Input processing
│   └── renderer.rs      # Graphics rendering
└── main.rs             # Application entry point
```

## 🎯 Game Rules

1. **Objective**: Arrange falling tetrominoes to complete horizontal lines
2. **Scoring System**:
   - 1 line: 100 points × level
   - 2 lines: 300 points × level  
   - 3 lines: 500 points × level
   - 4 lines: 800 points × level
3. **Progression**: Level increases every 10 cleared lines
4. **Speed**: Falling speed increases with each level
5. **Game Over**: When blocks stack to the top of the playfield

## 🔧 Technical Details

### Architecture

The game follows a modular architecture with clear separation of concerns:

- **Core Module**: Contains fundamental data structures and constants
- **Game Module**: Implements game logic and state management
- **System Module**: Handles input processing and rendering

### Dependencies

- [`macroquad`](https://crates.io/crates/macroquad): Cross-platform game engine
- Built with Rust 2021 edition

### Performance Features

- Efficient collision detection algorithms
- Optimized rendering with batch drawing
- Memory-safe implementation leveraging Rust's ownership system

## 🛠️ Development

### Building

```bash
# Development build
cargo build

# Release build (optimized)
cargo build --release

# Run tests
cargo test

# Check code quality
cargo clippy
```

### Code Organization

The project demonstrates several Rust best practices:

- **Module System**: Logical separation of game components
- **Enums**: Type-safe state management
- **Structs with Methods**: Encapsulated behavior
- **Pattern Matching**: Elegant state handling
- **Ownership**: Safe memory management

## 📚 Learning Resources

This project serves as an excellent example for learning:

1. **Rust Game Development**: Practical application of Rust concepts
2. **Game Architecture**: Modular design patterns
3. **State Management**: Handling complex game states
4. **Input Systems**: Event-driven programming
5. **Graphics Programming**: 2D rendering fundamentals

## 🤝 Contributing

Contributions are welcome! Feel free to:

- Report bugs or suggest features
- Submit pull requests
- Improve documentation
- Add new game modes or features

## 📄 License

This project is licensed under the MIT License - see the LICENSE file for details.

## 🙏 Acknowledgments

- Inspired by the classic Tetris game by Alexey Pajitnov
- Built with the excellent [Macroquad](https://macroquad.rs/) game engine
- Thanks to the Rust community for amazing tools and libraries

---

**Enjoy the game!** 🎮✨