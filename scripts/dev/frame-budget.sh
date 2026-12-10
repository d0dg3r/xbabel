#!/usr/bin/env bash
# Frame budget: how long does the Hub take per frame, per HubSection?
# Starts xbabel-app with the frame probe (XBABEL_FRAME_PROBE, frame_probe.rs) and GPUI's
# ZED_MEASUREMENTS, lets it walk every section, stops it, and prints a table plus the worst frames.
# It runs against your real config and accounts, like a normal start; it sends nothing itself.
# Usage: scripts/dev/frame-budget.sh [--call] [seconds-per-section] [rounds]
#   --call: builds with the dev fixtures (feature screenshot-fixtures) and starts a synthetic
#     connected Call (XBABEL_SCREEN=call-load): three cameras at 1280x720 and 30 fps plus one
#     screen share, delivered through the live event channel like a live Call. No second person.
#   FRAME_BUDGET_MS (default 16): draw p95 above this is red.
#   FRAME_STALL_MS (default 100): any UI-thread gap outside drawing above this is red.
#   FRAME_BIN: binary to run instead of building xbabel-app.
#   FRAME_LOG: keep the raw log at this path.
# Exit 0 = green, 1 = red, 2 = no frames, 3 = --call without its Call. See docs/agents/frame-budget.md.
set -euo pipefail
export PATH="/usr/bin:/bin:/usr/local/bin:$HOME/.cargo/bin:${PATH:-}"

CALL=""
if [[ "${1:-}" == "--call" ]]; then
  CALL=1
  shift
fi
PERIOD="${1:-3}"
ROUNDS="${2:-2}"
REPO="$(git rev-parse --show-toplevel)"
LOG="${FRAME_LOG:-$(mktemp -t xbabel-frames.XXXXXX)}"

cd "${REPO}"
if [[ -z "${FRAME_BIN:-}" ]]; then
  eval "$(./scripts/worktree-prep.sh 2>/dev/null)"
  BUILD_LOG="$(mktemp -t xbabel-frame-build.XXXXXX)"
  FEATURES=()
  [[ -n "${CALL}" ]] && FEATURES=(--features screenshot-fixtures)
  if ! cargo build -q -p xbabel-app --locked "${FEATURES[@]}" >"${BUILD_LOG}" 2>&1; then
    cat "${BUILD_LOG}" >&2
    exit 2
  fi
  FRAME_BIN="${CARGO_TARGET_DIR}/debug/xbabel-app"
fi

# Nine sections per round; setsid gives the app and its Teams windows one process group to stop.
SECONDS_TOTAL=$(( PERIOD * 9 * ROUNDS ))
echo "frame-budget: ${SECONDS_TOTAL}s, ${PERIOD}s per section, log ${LOG}" >&2
SCREEN=()
[[ -n "${CALL}" ]] && SCREEN=(XBABEL_SCREEN=call-load)
env "${SCREEN[@]}" ZED_MEASUREMENTS=1 XBABEL_FRAME_PROBE="${PERIOD}" setsid "${FRAME_BIN}" >"${LOG}" 2>&1 &
APP=$!
stop_app() {
  kill -TERM -- "-${APP}" 2>/dev/null || true
  sleep 2
  kill -KILL -- "-${APP}" 2>/dev/null || true
}
# The probe clock starts at the first frame; a cold start can take long, so wait for it first.
for _ in $(seq 1 240); do
  grep -q 'xbabel-frame-probe' "${LOG}" 2>/dev/null && break
  kill -0 "${APP}" 2>/dev/null || break
  sleep 0.5
done
# --call: the Hub logs one line once the synthetic Call is connected and delivering pictures.
if [[ -n "${CALL}" ]]; then
  for _ in $(seq 1 20); do
    grep -q -e 'xbabel-call-load connected' -e 'xbabel-screen-state' "${LOG}" 2>/dev/null && break
    kill -0 "${APP}" 2>/dev/null || break
    sleep 0.5
  done
  if grep -q 'xbabel-screen-state unknown call-load' "${LOG}" 2>/dev/null; then
    stop_app
    echo "frame-budget --call: this build lacks the dev fixtures (feature screenshot-fixtures)" >&2
    exit 3
  fi
  if ! grep -q 'xbabel-call-load connected' "${LOG}" 2>/dev/null; then
    stop_app
    echo "frame-budget --call: the synthetic Call did not connect ($(grep -m1 'xbabel-screen-state' "${LOG}" 2>/dev/null || echo "no line in ${LOG}"))" >&2
    exit 3
  fi
fi
sleep "${SECONDS_TOTAL}"
stop_app

python3 -I "${REPO}/scripts/dev/frame_budget.py" "${LOG}" "${FRAME_BUDGET_MS:-16}" "${FRAME_STALL_MS:-100}"
