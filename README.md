# retro-snake-rs

A classic 2000s mobile Snake game built in Rust with a modernized retro handheld UI, playable on **GitHub Pages (WASM)**, downloadable as a **Windows `.exe`** via GitHub Actions, and controllable via an **MCP (Model Context Protocol) server**.

## Features

- **Classic 2000s Handheld Feel**: Backlit LCD pixel matrix, subtle CRT/LCD scanlines (`[C]`), signal & battery bezel icons, directional snake eyes, flicking tongue, and tapered tail.
- **6 Retro Themes**: `Nokia 3310 LCD`, `Amber CRT`, `Cyber Mint`, `Pocket Slate`, `GameBoy Pocket`, and `Virtual Red`.
- **Classic Maze Presets**: `Open`, `Box`, `Tunnel`, and `Pillars` obstacle layouts (`[L]` or `MAZE` button).
- **Retro Power-Ups**: Spawns every 7 foods eaten — `Shield` (`S`, auto-deflects 1 lethal collision), `Slow-Mo` (`T`, temporary precision slowdown), and `2x Score` (`D`/`2`, doubles food & bonus points).
- **Combo Multiplier & Achievements**: Up to **4x** combo multiplier for rapid eating, floating score popups, particle bursts, screen shake, and 8 unlockable achievements.
- **Pure-Rust Chiptune SFX**: In-memory square-wave WAV synthesizer for eat, bonus, power-up, shield-save, turn, and game-over beeps (`[V]` or `SFX` toggle).
- **Desktop + Mobile Controls**: Keyboard, clickable D-Pad, and touch/mouse-drag swipe gestures directly on the LCD screen.
- **MCP Server (`retro-snake-mcp`)**: JSON-RPC 2.0 over stdio with built-in `auto_step` autopilot and `get_valid_moves`.

## Workspace Architecture

- `crates/snake-core`: Pure Rust deterministic game engine, maze generator, combo/achievements, retro themes, ASCII renderer, and unit tests.
- `crates/snake-app`: Modernized 2000s handheld UI & chiptune synthesizer built with `macroquad` (native Windows/Linux/macOS + `wasm32-unknown-unknown`).
- `crates/snake-mcp`: JSON-RPC 2.0 over stdio MCP server (`retro-snake-mcp`).

## Controls

- **Move**: `Arrow Keys` / `WASD`, on-screen D-Pad, or **swipe** on the LCD
- **Start / Restart**: `Space` / `Enter` or `START`
- **Pause / Resume**: `P` / `Esc` or `PAUSE`
- **Mode (`Classic` vs `Wrap`)**: `M` or `MODE`
- **Maze (`Open`, `Box`, `Tunnel`, `Pillars`)**: `L` or `MAZE`
- **Speed (`1`–`5`)**: Keys `1`–`5` or `SPD`
- **Retro Theme**: `T` or theme button
- **Sound Effects / Scanlines**: `V` (SFX) / `C` (Scanlines)

## Building & Testing

```bash
# Run core & MCP unit tests
cargo test -p snake-core -p snake-mcp

# Build WASM for GitHub Pages
rustup target add wasm32-unknown-unknown
cargo build -p snake-app --target wasm32-unknown-unknown --release

# Run the MCP server (stdio JSON-RPC 2.0)
cargo run -p snake-mcp
```

## MCP Server Interface

`retro-snake-mcp` implements MCP (`2024-11-05`) over `stdin`/`stdout`:

- **Tools**: `new_game`, `set_direction`, `step`, `auto_step`, `get_state`, `get_valid_moves`, `get_stats`, `toggle_pause`, `list_themes`
- **Resources**: `snake://board/ascii`, `snake://state/json`

Example MCP client configuration:

```json
{
  "mcpServers": {
    "retro-snake": {
      "command": "cargo",
      "args": ["run", "-q", "-p", "snake-mcp"]
    }
  }
}
```

## GitHub Pages & Windows Builds

- **GitHub Pages**: `.github/workflows/pages.yml` builds `retro-snake.wasm` and deploys `web/index.html` automatically on pushes to `main`.
- **Windows `.exe`**: `.github/workflows/windows.yml` builds `retro-snake.exe` and `retro-snake-mcp.exe` on `windows-latest` and uploads them as workflow artifacts.
