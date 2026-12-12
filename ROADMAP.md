# 21-Day Incremental Sprint Roadmap (2026-12-12 → 2027-01-02)

Target: **4–9 meaningful, tested commits per day** (`Asia/Jakarta` / WIB) on a daily feature branch (`feat/<topic>-YYYYMMDD`), keeping `cargo test -p snake-core -p snake-mcp`, `cargo fmt --all -- --check`, and `cargo build -p snake-app --target wasm32-unknown-unknown --release` green.

> **Branching Convention for Daily Runs**:
> Each day checks out from the latest sprint branch (or `origin/main` once merged), creates `feat/<topic>-YYYYMMDD`, implements the day's milestone across 4–9 clean atomic commits, updates this checklist, and pushes to `origin`.

## Week 1 — Core Gameplay & Handheld Polish (2026-12-12 → 2026-12-18)

- [x] **Day 1 (2026-12-12)** — Power-Up System (`Shield`, `SlowMo`, `DoubleScore`), shield auto-deflection, power-up chiptune SFX, MCP stats/autopilot integration, and 2 new retro handheld themes (`GameBoy Pocket`, `Virtual Red`). (`feat/powerups-and-roadmap-20261212`)
- [ ] **Day 2 (2026-12-13)** — New Classic Maze Presets (`Cross`, `Spiral`, `Checkerboard`, `Fortress`) + maze preview thumbnail on Menu screen + MCP `list_mazes` tool.
- [ ] **Day 3 (2026-12-14)** — Deterministic Replay Recorder & Playback (`ReplayLog` in `snake-core`), export/import replay JSON via MCP, and instant Replay Mode button on Game Over.
- [ ] **Day 4 (2026-12-15)** — Daily Challenge Mode (date-seeded deterministic board/maze/rules per `YYYY-MM-DD`) + Daily Challenge banner & MCP `daily_challenge` tool.
- [ ] **Day 5 (2026-12-16)** — Boss / Golden Apple Rush Event (multi-apple timed frenzy every 15 foods) + frenzy visual border glow & celebratory chiptune arpeggio.
- [ ] **Day 6 (2026-12-17)** — Persistent Local Leaderboard (Top 5 scores per mode/maze with 3-letter arcade initials) + native file persistence and Game Over high-score entry UI.
- [ ] **Day 7 (2026-12-18)** — Week 1 Polish & Refactor: extract HUD/keypad/renderer modules in `snake-app`, add property/edge-case tests in `snake-core`, and upgrade GitHub Pages web shell with theme sync.

## Week 2 — AI, Game Modes & Deeper Mechanics (2026-12-19 → 2026-12-25)

- [ ] **Day 8 (2026-12-19)** — Smart BFS/Hamiltonian-heuristic Autopilot in `snake-core` (shared by MCP `auto_step` and an optional in-game Demo/Attract Mode on the Menu screen).
- [ ] **Day 9 (2026-12-20)** — Time Attack Mode (90-second arcade sprint with bonus time apples) + countdown HUD timer and MCP support.
- [ ] **Day 10 (2026-12-21)** — Portal Pairs Mechanic (optional glowing teleport portals on the grid with safe exit logic, visual swirl, and teleport SFX).
- [ ] **Day 11 (2026-12-22)** — Poison / Rotten Apple Hazard (optional hard-mode hazard that trims score/length if eaten) + visual skull pixel sprite and autopilot avoidance.
- [ ] **Day 12 (2026-12-23)** — Achievement Gallery & Progress Screen (in-game overlay listing all achievements with lock/unlock badges, descriptions, and completion percentage).
- [ ] **Day 13 (2026-12-24)** — Retro Handheld Skins & Audio Engine Upgrade (multi-channel bass + lead chiptune menu jingle, volume control, and customizable shell bezel styles).
- [ ] **Day 14 (2026-12-25)** — Holiday / Winter Retro Theme (`Frost LCD`) + subtle falling pixel snow toggle + Week 2 comprehensive integration test suite.

## Week 3 — Arcade Progression, Accessibility & Release Polish (2026-12-26 → 2027-01-02)

- [ ] **Day 15 (2026-12-26)** — Endless Campaign / Stage Progression Mode (auto-advancing maze stages every 10 foods with stage-clear transition banner & bonus points).
- [ ] **Day 16 (2026-12-27)** — Ghost Rival Mode (race against your own previous best replay ghost rendered translucently on the LCD grid).
- [ ] **Day 17 (2026-12-28)** — Configurable Grid Sizes (`Small 16x12`, `Classic 20x16`, `Wide 26x20`) in UI and MCP + responsive cell scaling tests.
- [ ] **Day 18 (2026-12-29)** — Accessibility & Input Polish (high-contrast LCD theme, colorblind-friendly distinct item shapes, customizable keybindings preset, touch D-pad haptics/press states).
- [ ] **Day 19 (2026-12-30)** — MCP Protocol Enhancements (MCP prompts for AI Snake coaching, step-by-step trajectory analyzer tool, and structured JSON resource schema).
- [ ] **Day 20 (2026-12-31)** — Web Shell & WASM Performance Upgrade (localStorage bridge for WASM high scores/settings, mobile full-screen toggle, loading splash screen).
- [ ] **Day 21 (2027-01-02)** — Sprint Finale & Release Prep: full benchmark & soak tests, clippy/fmt cleanup across workspace, changelog summary, and release documentation.
