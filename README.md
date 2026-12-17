# Ms. Pac-Man — Native Rust Arcade Edition

A standalone native Rust implementation of Midway/Namco's **Ms. Pac-Man** (1981) featuring:

- **Zero external ROM dependency at build or runtime**: All decoded 8×8 character tiles (`TILES_8X8`), 16×16 sprites (`SPRITES_16`, including Ms. Pac-Man with red bow, ghosts, and all 7 fruits), `82s123.7f`/`82s126.4a` color palettes, and 8×32 Namco WSG waveforms (`WSG_WAVEFORMS`) are compiled directly into `src/assets.rs`.
- **Defaults to Free Play** (`F3` toggles between `FREE PLAY` and `COIN-OP`).
- **Authentic Ms. Pac-Man Gameplay**:
  - 4 distinct colorful filled-wall Ms. Pac-Man mazes (Pink, Cyan, Orange, Royal Blue) with multiple side warp tunnels cycling across levels
  - **Blinky**, **Pinky**, **Inky**, and **Sue** with semi-random scatter AI, frightened blue combo chains (`200`–`1,600`), and retreating eyes
  - **Bouncing Moving Bonus Fruit** entering and exiting via side tunnels (`Cherry` -> `Strawberry` -> `Orange` -> `Pretzel` -> `Apple` -> `Pear` -> `Banana` -> random)
  - Iconic spinning Ms. Pac-Man death animation, chasing-bulb `"MS PAC-MAN"` Attract marquee, extra life at `10,000`, 1P / 2P alternating play, and Top-5 3-letter High Score entry
- **Native 44,100 Hz Namco WSG Synthesizer** (`src/audio.rs` + `src/audio_macos.rs`):
  - Jazzy Ms. Pac-Man start jingle, rising ghost siren, waka-waka eat-dot chirps, frightened & eyes warbles, fruit bounce boing, ghost pop, death slide, extra life chime, and coin SFX
- **Full Game Controller Support**: Auto-detect + selectable profiles for **PS5 DualSense**, **Xbox**, and **Generic** gamepads via macOS `GameController.framework` & `IOHIDManager`

## Controls

| Action | Keyboard | PS5 DualSense | Xbox | Generic Pad |
| --- | --- | --- | --- | --- |
| Move | Arrow Keys / WASD | Left Stick / D-Pad | Left Stick / D-Pad | Stick / D-Pad |
| Confirm (Initials) | Space / Z / Ctrl | Cross / Circle | A / B | S / E |
| Insert Coin (Coin-Op) | `5` / `C` | Create / L1 | View / LB | Select / L1 |
| 1P Start | `1` / `Enter` | Options | Menu | Start |
| 2P Start | `2` | R1 / Touchpad | RB / Share | R1 |
| Toggle Free Play / Coin-Op | `F3` | — | — | — |
| Cycle Pad Profile | `F5` | R3 | R3 | R3 |
| Status & Controller Panel | `Tab` / `E` | L3 / PS | L3 / Xbox | L3 / Home |
| Mute / Pause / Step / Reset | `M` / `P` / `.` / `R` | — | — | — |

## Build & Test

```bash
cargo test --offline
cargo build --release --offline
cargo run --release --offline
```
