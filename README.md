# 🎄 SLEIGH WARS: GALACTIC GIFT RUN 🚀

> Pilot Santa's weaponized sleigh-starship through a snowy neon galaxy to protect Christmas deliveries!

![Turbo Game](https://img.shields.io/badge/Turbo-Game-red)
![Rust](https://img.shields.io/badge/Rust-2021-orange)
![Resolution](https://img.shields.io/badge/Resolution-256x512-blue)

## 🎮 Overview

The galaxy is under attack! Grinch aliens, evil snowmen, corrupted elves, and mischievous penguins threaten to destroy Christmas forever. As Santa, pilot your rocket-powered sleigh through the Northern Lights, blast enemies with snowballs and candy canes, and deliver presents across the cosmos!

## ✨ Features

- 4 unique enemy types with distinct behaviors
- 5 power-ups with visual effects
- Dynamic background with aurora borealis and falling snow
- Polished UI with animated menus

## 🎮 Controls

| Input | Action |
|-------|--------|
| Arrow Keys | Move |
| Z / A | Fire |
| X / B | Use Bomb |
| Enter / Start | Pause |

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
├── lib.rs           # Game loop, screens, UI
└── model/
    ├── enemy.rs     # Enemy types and behaviors
    ├── player.rs    # Player controls and HUD
    ├── powerup.rs   # Power-up system
    └── projectile.rs # Projectile physics
```

## 🔧 Tech Stack

- **Engine**: Turbo Game Engine
- **Language**: Rust (2021 edition)
- **Target**: WebAssembly
- **SDK**: turbo-genesis-sdk 5.0.0

---

**🎅 Save the Galaxy, Deliver the Gifts! 🚀🎄**
