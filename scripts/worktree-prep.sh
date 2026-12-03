#!/usr/bin/env bash
# Prep a ticket worktree for /implement-spec (path deps + shared target).
# Usage: from repo root or any worktree:
#   ./scripts/worktree-prep.sh
#   ./scripts/worktree-prep.sh /path/to/xbabel/.worktrees/hub-shell-03
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

REPO_ROOT="$(git -C "${1:-.}" rev-parse --show-toplevel 2>/dev/null || true)"
if [[ -z "${REPO_ROOT}" ]]; then
  echo "worktree-prep: not inside a git worktree" >&2
  exit 1
fi

PRIMARY="$(git -C "${REPO_ROOT}" worktree list --porcelain | awk '/^worktree /{print $2; exit}')"
WORKTREES_DIR="${PRIMARY}/.worktrees"
mkdir -p "${WORKTREES_DIR}"

TEAMS_SRC="${XBABEL_RUSTY_TEAMS:-${PRIMARY}/../rusty-teams}"
TEAMS_LINK="${WORKTREES_DIR}/rusty-teams"
if [[ -d "${TEAMS_SRC}" ]]; then
  ln -snf "${TEAMS_SRC}" "${TEAMS_LINK}"
  echo "worktree-prep: linked ${TEAMS_LINK} -> ${TEAMS_SRC}"
else
  echo "worktree-prep: skip rusty-teams link (missing ${TEAMS_SRC}; set XBABEL_RUSTY_TEAMS)" >&2
fi

export CARGO_TARGET_DIR="${PRIMARY}/target-shared"
mkdir -p "${CARGO_TARGET_DIR}"
echo "worktree-prep: CARGO_TARGET_DIR=${CARGO_TARGET_DIR}"
echo "worktree-prep: discard Cargo.lock path-dep noise; never commit it from a ticket worktree"
