# Contributing & Daily Collaboration Rules

## 1. Feature Branch Rule
- Always create a new feature branch from `main` (e.g., `feat/<topic>-YYYYMMDD`) before making changes.
- Never commit directly to `main`. Open a Pull Request once checks pass.

## 2. Two-Part Daily Commit & Push Rule (`Asia/Jakarta`)
1. **Your Part (User)**:
   - Work on your feature branch and commit & push your progress during the day.
2. **Automatic Day-Change Fallback (Assistant / Automation)**:
   - At **09:00 WIB (`Asia/Jakarta`)**: Daily incremental improvement run (3–10 real commits on a new feature branch, tested & pushed).
   - At **23:50 WIB (`Asia/Jakarta`)** (before day change): Check if you have already committed/pushed today.
     - If there are uncommitted changes or unpushed commits locally, stage, format, test, commit, and push them on a feature branch.
     - If no commits/pushes were made by you today, automatically create a feature branch, make an incremental improvement (passing `cargo test` and WASM build), and push it to GitHub.

You can also run the fallback check manually or via local cron using `scripts/auto_push_fallback.sh`.
