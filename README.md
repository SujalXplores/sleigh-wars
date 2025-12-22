# 🎄 SLEIGH WARS: GALACTIC GIFT RUN 🚀

> **Pilot Santa's weaponized sleigh-starship through a snowy neon galaxy to protect Christmas deliveries!**

![Turbo Game](https://img.shields.io/badge/Turbo-Game-red)
![Christmas 2025](https://img.shields.io/badge/Christmas-2025-green)

## 🎮 Game Overview

The galaxy is under attack! Grinch aliens, evil snowmen, and the dreaded Krampus threaten to destroy Christmas forever. As Santa, pilot your rocket-powered sleigh through the Northern Lights, blast enemies with snowballs and candy canes, and deliver presents across the cosmos!

## ✨ Features

- **15 Waves** of increasing difficulty
- **Boss Battles** against Giant Krampus Ship & Abominable Snowmonster
- **5 Enemy Types**: Grinch aliens, evil snowmen, corrupted elves, mischievous penguins
- **6 Power-ups** to collect
- **Combo System** for "Presents Delivered" multipliers
- **Performance Rating** at victory

## 👾 Enemy Types

| Enemy | Behavior |
|-------|----------|
| Grinch Alien | Sine wave movement |
| Evil Snowman | Fast zigzag pattern |
| Tank Snowmonster | Slow, high HP, shoots |
| Corrupted Elf | Drops fruitcake bombs |
| Mischievous Penguin | Erratic movement, shoots |

## ⚡ Power-Ups

- ☕ **Hot Cocoa** - Restore 1 HP
- 🔔 **Golden Bell** - Spread shot (jingle bells)
- ⭐ **Glowing Star** - Rapid fire upgrade
- 🎄 **Christmas Tree Bomb** - Ornament explosion (screen clear)
- 🔴 **Rudolph's Nose** - Speed boost
- 🍪 **Milk & Cookies** - Extra life

## 🎮 Controls

| Input | Action |
|-------|--------|
| Arrow Keys | Move Santa's Sleigh |
| A | Fire snowballs/candy canes |
| B | Use Christmas Tree Bomb |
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

## 🎨 Theme & Assets

### Player & Ship
- 🛷 **Ship** → Santa's rocket-powered sleigh
- ✨ **Boost Trail** → Glowing red/green sparkles & snow particles
- 🛡️ **Shield** → Golden Christmas wreath / snow globe bubble

### Weapons & Projectiles
- ❄️ **Bullets** → Snowballs, candy canes, ornaments
- 🎁 **Missiles** → Wrapped presents, fruitcakes
- 🍬 **Laser Beam** → Peppermint spiral beam
- 🔔 **Spread Shot** → Jingle bells

### Environment
- 🌌 **Background** → Starry night with Northern Lights, snowy planets
- ☄️ **Asteroids** → Giant snowballs, frozen comets, ice chunks
- 🎁 **Collectibles** → Scattered gift boxes, lost toys

### UI & Effects
- 📊 **Score** → "Presents Delivered"
- 💡 **Health Bar** → String of Christmas lights (lights go out as damaged)
- 💥 **Explosions** → Burst of confetti, ribbons, and sparkles
- 🔤 **Font Style** → Festive, snowy, candy cane striped

### Audio (Planned)
- 🎵 **BGM** → Upbeat electronic remix of Christmas carols
- 🔊 **Shooting SFX** → Sleigh bells, whoosh sounds
- 💫 **Explosion SFX** → Magical "poof" with jingle

## 🛠️ Technical

- **Engine**: Turbo Game Engine
- **Language**: Rust
- **Resolution**: 256x240
- **SDK**: turbo-genesis-sdk 5.0.0

---

**🎅 Save the Galaxy, Deliver the Gifts! 🚀🎄**
