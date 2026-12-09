#!/usr/bin/env bash
# Frame budget: how long does the Hub take per frame, per HubSection?
# Starts xbabel-app with the frame probe (XBABEL_FRAME_PROBE, frame_probe.rs) and GPUI's
# ZED_MEASUREMENTS, lets it walk every section, stops it, and prints a table plus the worst frames.
# It runs against your real config and accounts, like a normal start; it sends nothing itself.
# Usage: scripts/dev/frame-budget.sh [seconds-per-section] [rounds]
#   FRAME_BUDGET_MS (default 16): draw p95 above this is red.
#   FRAME_STALL_MS (default 100): any UI-thread gap outside drawing above this is red.
#   FRAME_BIN: binary to run instead of building xbabel-app.
#   FRAME_LOG: keep the raw log at this path.
# Exit 0 = green, 1 = red, 2 = no frames. See docs/agents/frame-budget.md.
set -euo pipefail
export PATH="/usr/bin:/bin:/usr/local/bin:$HOME/.cargo/bin:${PATH:-}"

PERIOD="${1:-3}"
ROUNDS="${2:-2}"
REPO="$(git rev-parse --show-toplevel)"
LOG="${FRAME_LOG:-$(mktemp -t xbabel-frames.XXXXXX)}"

cd "${REPO}"
if [[ -z "${FRAME_BIN:-}" ]]; then
  eval "$(./scripts/worktree-prep.sh 2>/dev/null)"
  BUILD_LOG="$(mktemp -t xbabel-frame-build.XXXXXX)"
  if ! cargo build -q -p xbabel-app --locked >"${BUILD_LOG}" 2>&1; then
    cat "${BUILD_LOG}" >&2
    exit 2
  fi
  FRAME_BIN="${CARGO_TARGET_DIR}/debug/xbabel-app"
fi

# Nine sections per round; setsid gives the app and its Teams windows one process group to stop.
SECONDS_TOTAL=$(( PERIOD * 9 * ROUNDS ))
echo "frame-budget: ${SECONDS_TOTAL}s, ${PERIOD}s per section, log ${LOG}" >&2
ZED_MEASUREMENTS=1 XBABEL_FRAME_PROBE="${PERIOD}" setsid "${FRAME_BIN}" >"${LOG}" 2>&1 &
APP=$!
# The probe clock starts at the first frame; a cold start can take long, so wait for it first.
for _ in $(seq 1 240); do
  grep -q 'xbabel-frame-probe' "${LOG}" 2>/dev/null && break
  kill -0 "${APP}" 2>/dev/null || break
  sleep 0.5
done
sleep "${SECONDS_TOTAL}"
kill -TERM -- "-${APP}" 2>/dev/null || true
sleep 2
kill -KILL -- "-${APP}" 2>/dev/null || true

python3 -I "${REPO}/scripts/dev/frame_budget.py" "${LOG}" "${FRAME_BUDGET_MS:-16}" "${FRAME_STALL_MS:-100}"
