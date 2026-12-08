# retro-snake-rs

A classic 2000s mobile Snake game built in Rust with a modernized retro handheld UI, playable on **GitHub Pages (WASM)**, downloadable as a **Windows `.exe`** via GitHub Actions, and controllable via an **MCP (Model Context Protocol) server**.

## Workspace Architecture

- `crates/snake-core`: Pure Rust deterministic game engine, retro color themes, ASCII renderer, and unit tests.
- `crates/snake-app`: Modernized 2000s handheld UI built with `macroquad` (runs natively on Windows/Linux/macOS and in browsers via `wasm32-unknown-unknown`).
- `crates/snake-mcp`: JSON-RPC 2.0 over stdio MCP server (`retro-snake-mcp`) exposing Snake tools and resources.

## Controls

- **Move**: `Arrow Keys` / `WASD` or click/tap the on-screen D-Pad
- **Start / Restart**: `Space` / `Enter` or `START` button
- **Pause / Resume**: `P` / `Esc` or `PAUSE` button
- **Toggle Mode** (`Classic` walls vs `Wrap`-around): `M` or `MODE` button
- **Speed Level** (`1`–`5`): Keys `1`–`5`
- **Switch Retro Theme**: `T` or theme button (`Nokia 3310 LCD`, `Amber CRT`, `Cyber Mint`, `Pocket Slate`)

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

- **Tools**: `new_game`, `set_direction`, `step`, `get_state`, `toggle_pause`, `list_themes`
- **Resources**: `snake://board/ascii`, `snake://state/json`

## GitHub Pages & Windows Builds

- **GitHub Pages**: `.github/workflows/pages.yml` builds `retro-snake.wasm` and deploys `web/index.html` automatically on pushes to `main`. (Enable *Settings → Pages → Source: GitHub Actions* in the repo.)
- **Windows `.exe`**: `.github/workflows/windows.yml` builds `retro-snake.exe` and `retro-snake-mcp.exe` on `windows-latest` and uploads them as workflow artifacts.
