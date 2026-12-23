#!/usr/bin/env bash
# Zweck: Skill, Vendor-README und Skills-Cheat-Sheet nennen den Tageslauf und das Ja vor dem Take.
# Aufruf: ./scripts/test-upstream-daily-sync-docs.sh
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"

fail() {
  echo "[test-upstream-daily-sync-docs] FAIL: $*" >&2
  exit 1
}

skill="$ROOT/.agents/skills/upstream-daily-sync/SKILL.md"
[[ -f "$skill" ]] || fail "skill missing: $skill"

grep -q 'Cherry-pick starts only after a yes' "$skill" || fail "skill does not stop the daily run at the briefing"
grep -q 'Hub tests and recorded live findings win' "$skill" || fail "skill does not name the adaptation rule"
grep -q 'port, already, or skip' "$skill" || fail "skill does not name port, already, or skip for browser, call, and chat UI"

readme="$ROOT/vendor/teams-engine/README.md"
grep -q 'upstream-inventory.sh' "$readme" || fail "vendor README does not name the inventory command"
grep -q 'daily briefing' "$readme" || fail "vendor README does not name the daily briefing"
grep -q 'no automirror' "$readme" || fail "vendor README dropped the no-automirror policy"

grep -q 'upstream-daily-sync' "$ROOT/docs/skills.md" || fail "docs/skills.md does not list the daily sync skill"

echo "[test-upstream-daily-sync-docs] OK"
