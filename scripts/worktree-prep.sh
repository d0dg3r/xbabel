#!/usr/bin/env bash
# Prep a ticket worktree for /implement-spec (shared Cargo target).
# Usage: from repo root or any worktree:
#   ./scripts/worktree-prep.sh
#   ./scripts/worktree-prep.sh /path/to/xbabel/.worktrees/<ticket>
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

REPO_ROOT="$(git -C "${1:-.}" rev-parse --show-toplevel 2>/dev/null || true)"
if [[ -z "${REPO_ROOT}" ]]; then
  echo "worktree-prep: not inside a git worktree" >&2
  exit 1
fi

PRIMARY="$(git -C "${REPO_ROOT}" worktree list --porcelain | awk '/^worktree /{print $2; exit}')"
export CARGO_TARGET_DIR="${PRIMARY}/target-shared"
mkdir -p "${CARGO_TARGET_DIR}"
echo "worktree-prep: CARGO_TARGET_DIR=${CARGO_TARGET_DIR}"
echo "worktree-prep: Teams Engine is in-tree (vendor/teams-engine); no sibling link"
echo "worktree-prep: discard Cargo.lock path-dep noise; never commit it from a ticket worktree"
