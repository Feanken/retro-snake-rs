#!/usr/bin/env bash
set -euo pipefail

# Checks if any commit was made today (Asia/Jakarta).
# If there are uncommitted/unpushed changes, commits on a feature branch and pushes to origin.

TZ_NAME="Asia/Jakarta"
TODAY="$(TZ="$TZ_NAME" date +%Y-%m-%d)"
BRANCH="$(git rev-parse --abbrev-ref HEAD)"

echo "Checking commits for $TODAY ($TZ_NAME) on branch $BRANCH..."

# Ensure we never push directly to main
if [[ "$BRANCH" == "main" ]]; then
  NEW_BRANCH="feat/auto-eod-${TODAY//-/}"
  git checkout -b "$NEW_BRANCH"
  BRANCH="$NEW_BRANCH"
fi

if [[ -n "$(git status --porcelain)" ]]; then
  echo "Uncommitted changes detected. Formatting, testing, committing, and pushing..."
  cargo fmt --all
  cargo test -p snake-core -p snake-mcp
  git add -A
  git commit -m "chore(auto-eod): save daily progress ($TODAY)"
  git push -u origin "$BRANCH"
  exit 0
fi

# Check if current branch has unpushed commits ahead of origin
if git rev-parse --verify "origin/$BRANCH" >/dev/null 2>&1; then
  AHEAD="$(git rev-list --count "origin/$BRANCH..HEAD")"
  if [[ "$AHEAD" -gt 0 ]]; then
    echo "Found $AHEAD unpushed commit(s). Pushing to origin/$BRANCH..."
    cargo test -p snake-core -p snake-mcp
    git push origin "$BRANCH"
    exit 0
  fi
fi

TODAY_COMMITS="$(TZ="$TZ_NAME" git log --since="$TODAY 00:00:00 +0700" --oneline --all | wc -l | tr -d ' ')"
if [[ "$TODAY_COMMITS" -eq 0 ]]; then
  echo "No commits found today ($TODAY). Ready for fallback improvement."
  exit 2
fi

echo "Already committed and pushed today ($TODAY_COMMITS commit(s) found)."
