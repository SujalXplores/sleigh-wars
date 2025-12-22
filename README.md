# 🎄 SLEIGH WARS: GALACTIC GIFT RUN

> Pilot Santa's weaponized sleigh-starship through a snowy neon galaxy to protect Christmas deliveries!

![Turbo Game](https://img.shields.io/badge/Turbo-Game-red)
![Rust](https://img.shields.io/badge/Rust-2024-orange)
![Version](https://img.shields.io/badge/Version-0.1.0-blue)
![Resolution](https://img.shields.io/badge/Resolution-256x512-blue)

## 🎮 Overview

The galaxy is under attack! Evil snowmen, corrupted elves, and mischievous penguins threaten to destroy Christmas forever. As Santa, pilot your rocket-powered sleigh through the Northern Lights, blast enemies with snowballs and candy canes, and deliver presents across the cosmos!

## ✨ Features

- 3 unique enemy types with distinct behaviors
- 5 power-ups with visual effects
- Dynamic background with aurora borealis and falling snow
- Polished UI with animated menus
- Persistent high scores (saves locally on desktop, localStorage on web)
- Optimized performance with entity limits and pre-allocated memory
- Clean, modular Rust codebase following best practices

## 🔧 Code Quality & Performance

This project has been refined for high code quality and optimal performance:

- **Linting & Standards**: All Clippy warnings resolved; code adheres to Rust 2024 best practices.
- **Modular Architecture**: Core game logic separated into `game.rs` for maintainability.
- **Memory Optimization**: Vectors pre-allocated with capacity limits to prevent reallocations.
- **Entity Management**: Capped enemies (24 max), projectiles (100 max), and power-ups (10 max) for consistent performance.
- **WASM Efficiency**: Release builds optimized for web deployment (~150KB bundle size).

## Game Elements

### Power-ups
| Sprite | Name | Description |
|--------|------|-------------|
| ![Santa Hat](sprites/santa_hat.png) | Santa Hat | Triple bullet spread shot for 20 seconds |
| ![Candy Stick](sprites/candy_stick.png) | Candy Stick | Speed boost for 8 seconds |
| ![Cookie](sprites/cookie.png) | Cookie | Restore 1 HP |
| ![Present](sprites/present.png) | Present | Gain 1 bomb |
| ![Star](sprites/star.gif) | Star | Increase max HP by 1 and restore 1 HP |

### Enemies
| Sprite | Name | Description |
|--------|------|-------------|
| ![Snowman](sprites/snowman.png) | Evil Snowman | HP: 6, Points: 25, Zigzags while descending, shoots rarely |
| ![Elf](sprites/elf.png) | Corrupted Elf | HP: 3, Points: 20, Moves straight down, shoots frequently |
| ![Penguin](sprites/penguin.png) | Mischievous Penguin | HP: 2, Points: 10, Erratic horizontal movement, shoots moderately |

### Player & Projectiles
| Sprite | Name | Description |
|--------|------|-------------|
| ![Santa Sleigh](sprites/santa_sleigh.png) | Santa's Sleigh | Your weaponized sleigh-starship |
| ![Player Projectile](sprites/projectile_player.gif) | Snowball | Your primary weapon |
| ![Enemy Projectile](sprites/projectile_enemy.gif) | Enemy Projectile | Dodge these! |

## 🎮 Controls

| Input | Action |
|-------|--------|
| Arrow Keys | Move |
| Space | Fire |
| B | Use Bomb |
| P | Pause |
| Enter | Resume (when paused) |

## 🚀 Quick Start

1. Download [Turbo CLI](https://github.com/super-turbo-society/turbo-cli/releases) (v0.9.0+)
2. Run:
```powershell
.\build_and_run.ps1
```
3. Open `http://localhost:8080`

## 🛠️ Manual Build

```bash
cargo build --release --target wasm32-unknown-unknown
turbo export . -o www
cd www && node server.js
```

## 📁 Project Structure

```
src/
├── lib.rs           # Entry point, rendering, and constants
└── model/
    ├── enemy.rs     # Enemy types and behaviors
    ├── highscores.rs # Persistent high score system
    ├── player.rs    # Player controls and HUD
    ├── powerup.rs   # Power-up system
    └── projectile.rs # Projectile physics
```

## 🔧 Tech Stack

- **Engine**: Turbo Game Engine
- **Language**: Rust (2024 edition) with Clippy linting
- **Target**: WebAssembly (optimized release builds)
- **SDK**: turbo-genesis-sdk 5.2.1
- **Performance**: Pre-allocated vectors, entity limits, modular code

## Credits

### Assets
- Sprites and graphics sourced from:
  - [Itch.io](https://itch.io/)
  - [Craftpix](https://craftpix.net/)
  - [Game Art 2D](https://www.gameart2d.com/)

### Development
- Built with [Turbo Game Engine](https://github.com/super-turbo-society/turbo)
- Rust programming language

## License
This project is licensed under the MIT License. See [LICENSE](LICENSE) for more details.

---

**🎅 Save the Galaxy, Deliver the Gifts! 🚀🎄**
