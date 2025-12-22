# 🎄 SLEIGH WARS: GALACTIC GIFT RUN 🚀

> **Pilot Santa's weaponized sleigh-starship through a snowy neon galaxy to protect Christmas deliveries!**

![Turbo Game](https://img.shields.io/badge/Turbo-Game-red)
![Christmas 2025](https://img.shields.io/badge/Christmas-2025-green)
![Resolution](https://img.shields.io/badge/Resolution-256x512-blue)

## 🎮 Game Overview

The galaxy is under attack! Grinch aliens, evil snowmen, corrupted elves, and mischievous penguins threaten to destroy Christmas forever. As Santa, pilot your rocket-powered sleigh through the Northern Lights, blast enemies with snowballs and candy canes, and deliver presents across the cosmos!

**Endless Survival Action** - How many gifts can you deliver before the Grinch wins?

## ✨ Features

- **Endless Gameplay** - Survive as long as possible in this infinite runner-style shooter
- **4 Enemy Types** - Face increasingly challenging alien invaders
- **5 Power-ups** - Collect magical Christmas items to boost your sleigh
- **Dynamic Background** - Twinkling stars, aurora borealis, and falling snow
- **Pause System** - Take a break during intense battles
- **Retro Pixel Art** - Charming 256x512 resolution graphics

## 👾 Enemy Types

| Enemy | Behavior | HP | Difficulty |
|-------|----------|----|------------|
| 👽 **Grinch Alien** | Sine wave movement, basic threat | 4 | Easy |
| ☃️ **Evil Snowman** | Fast zigzag pattern, hard to hit | 6 | Medium |
| 🧝 **Corrupted Elf** | Drops fruitcake bombs, shoots frequently | 3 | Hard |
| 🐧 **Mischievous Penguin** | Erratic movement, unpredictable | 2 | Medium |

## ⚡ Power-Ups

Collect falling Christmas items to power up your sleigh!

| Power-up | Effect | Duration | Rarity |
|----------|--------|----------|--------|
| 🍪 **Cookies** | Restore 1 HP instantly | Instant | Common (35%) |
| 🎩 **Santa Hat** | Triple spread shot | 10 seconds | Uncommon (20%) |
| 💡 **Light Bulb** | Screen-clearing bomb (stored) | Stored | Rare (15%) |
| ⭐ **Star** | Extra life (+1 max HP) | Permanent | Very Rare (10%) |
| 🍭 **Candy Stick** | Speed boost | 8 seconds | Uncommon (20%) |

## 🎮 Controls

| Input | Action |
|-------|--------|
| ⬆️⬇️⬅️➡️ **Arrow Keys** | Move Santa's Sleigh |
| 🅰️ **A** / **Z** | Fire snowballs/candy canes |
| 🅱️ **B** / **X** | Use Christmas Tree Bomb |
| 🎮 **Start** / **Enter** | Start game / Pause during game |

## 🚀 How to Run

### Prerequisites
- Rust with `wasm32-unknown-unknown` target
- [Turbo CLI](https://github.com/super-turbo-society/turbo-cli/releases) (v0.9.0+)
- Node.js (for local server)

### Quick Start (One Command)

Run the included PowerShell script:

```powershell
.\build_and_run.ps1
```

This will build the WASM, export to web format, and start the server at `http://localhost:8080`.

### Manual Steps

1. **Build WASM**:
```bash
cargo build --release --target wasm32-unknown-unknown
```

2. **Export to web** (requires Turbo CLI):
```bash
.\turbo-cli\turbo-0.9.0-x86_64-pc-windows-gnu\turbo.exe export . -o www
```

3. **Start server**:
```bash
cd www
node server.js
```

4. **Open browser** at `http://localhost:8080`

## 🎨 Visual Effects

### 🌌 Dynamic Background
- **Twinkling Stars**: 30 randomly positioned stars that pulse with varying brightness
- **Northern Lights**: Three animated aurora waves in green, purple, and cyan
- **Falling Snow**: 20 particles drifting down with realistic movement

### 🎅 Player Effects
- **Sleigh Trail**: Red and green sparkles when moving
- **Shield Glow**: Golden wreath effect when recently hit
- **Power-up Indicators**: HUD icons with timer bars for active boosts

### 💥 Combat Effects
- **Projectile Trails**: Snowball sparkles and enemy smoke particles
- **Hit Explosions**: Confetti bursts with festive colors
- **Screen Shake**: Camera effects for bombs and damage

## 🛠️ Technical

- **Engine**: Turbo Game Engine
- **Language**: Rust
- **Resolution**: 256x512
- **SDK**: turbo-genesis-sdk 5.0.0
- **Target**: WebAssembly (WASM)

---

**🎅 Save the Galaxy, Deliver the Gifts! 🚀🎄**
