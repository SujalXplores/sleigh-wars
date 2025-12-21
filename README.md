# 🎄 CHRISTMAS BLASTER 🎄

> **A Festive Space Shooter - Save Christmas from the Evil Snowman Invasion!**

![Turbo Game](https://img.shields.io/badge/Turbo-Game-red)
![Christmas 2024](https://img.shields.io/badge/Christmas-2024-green)

## 🎮 Game Overview

The Evil Snowman Army has invaded! As Santa, you must blast through waves of enemies, defeat epic bosses, collect power-ups, and save Christmas!

## ✨ Features

- **15 Waves** of increasing difficulty
- **Boss Battles** every 5 waves against Frosty the Destroyer
- **5 Enemy Types** with unique behaviors
- **6 Power-ups** to collect
- **Combo System** for score multipliers
- **Performance Rating** at victory

## 👾 Enemy Types

| Enemy | Behavior |
|-------|----------|
| Basic Snowman | Sine wave movement |
| Speed Snowman | Fast zigzag pattern |
| Tank Snowman | Slow, high HP, shoots |
| Bomber Snowman | Drops bombs downward |
| Evil Elf | Erratic movement, shoots |

## ⚡ Power-Ups

- ❤️ **Health** - Restore 1 HP
- 🟢 **Spread Shot** - 3-way fire
- 🟡 **Rapid Fire** - Fast shooting
- 🟣 **Power Shot** - Double damage
- 💣 **Bomb** - Screen clear ability
- ⭐ **Extra Life** - +1 max HP

## 🎮 Controls

| Input | Action |
|-------|--------|
| Arrow Keys | Move Santa |
| A | Fire snowballs |
| B | Use bomb |
| Start | Start game |

## 🚀 How to Run

### Prerequisites
- Rust with `wasm32-unknown-unknown` target
- [Turbo CLI](https://github.com/super-turbo-society/turbo-cli/releases) (v0.9.0+)
- Python 3 (for local server)

### Build & Run (Windows)

1. **Download Turbo CLI** from releases and extract it

2. **Export the game** to web format:
```bash
.\turbo-cli\turbo-0.9.0-x86_64-pc-windows-gnu\turbo.exe export . -o www
```

3. **Start local server**:
```bash
cd www
python -m http.server 8080
```

4. **Open browser** at `http://localhost:8080`

### Quick Commands
```bash
# Build only (creates WASM)
cargo build --release --target wasm32-unknown-unknown

# Export to www folder (compiles + bundles assets into main.turbo)
.\path\to\turbo.exe export . -o www
```

## 🏅 Performance Ratings

| Rating | Criteria |
|--------|----------|
| S+ PERFECT | No damage taken |
| A EXCELLENT | Less than 5 hits |
| B GREAT | Less than 10 hits |
| C GOOD | Completed the game |

## 🎨 Assets Used

All Christmas-themed sprites included:
- Santa (player)
- Snowman enemies (basic, speed, tank, bomber)
- Evil Elf enemy
- Frosty boss
- Snowball & candy cane projectiles
- Heart & coin UI
- Snow background & snowflake effects

## 🛠️ Technical

- **Engine**: Turbo Game Engine
- **Language**: Rust
- **Resolution**: 256x240
- **SDK**: turbo-genesis-sdk 5.2.1

---

**🎅 Save Christmas! 🎄**
