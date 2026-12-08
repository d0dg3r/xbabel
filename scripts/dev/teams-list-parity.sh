#!/usr/bin/env bash
# Live check: does the Hub's Conversation list match the Teams web client? (ADR-0033)
# Needs a running xbabel with signed-in Teams Org and Personal sessions.
# Read-only: dumps raw provider rows and the Org Favorites folder, reads the web chat tree, reads hub.sqlite.
# Work files land in ${PARITY_DIR:-$(mktemp -d)} and hold chat ids and message
# previews, never tokens. Exit 0 = green, 1 = red. See docs/agents/teams-live-probes.md.
set -euo pipefail
export PATH="/usr/bin:/bin:/usr/local/bin:$HOME/.cargo/bin:${PATH:-}"

REPO="$(git rev-parse --show-toplevel)"
DEV="${REPO}/scripts/dev"
DB="${XBABEL_HUB_DB:-$HOME/.local/share/xbabel/hub.sqlite}"
WORK="${PARITY_DIR:-$(mktemp -d)}"

# The session profile is teams-<kind>-<slot>; its slot is the account id's tail.
session() { pgrep -af "user-data-dir=.*/teams-$1-[0-9]+ .*remote-debugging-port" | head -1 || true; }
slot() { session "$1" | grep -oE "teams-$1-[0-9]+" | head -1 | grep -oE '[0-9]+$' || true; }
port() { session "$1" | grep -oE 'remote-debugging-port=[0-9]+' | head -1 | cut -d= -f2 || true; }
ORG_SLOT="$(slot org)"; ORG_PORT="$(port org)"
PER_SLOT="$(slot personal)"; PER_PORT="$(port personal)"
if [[ -z "${ORG_PORT}" || -z "${PER_PORT}" ]]; then
  echo "teams-list-parity: no running Teams Org and Personal session (start xbabel first)" >&2
  exit 2
fi

cd "${REPO}"
eval "$(./scripts/worktree-prep.sh 2>/dev/null)"
CDP_ENDPOINT="http://127.0.0.1:${ORG_PORT}" DUMP_PATH="${WORK}/raw_org.jsonl" \
  FAVORITES_PATH="${WORK}/org_favorites.txt" cargo run -q -p chatsvc --example conversation_rows_probe >/dev/null
CDP_ENDPOINT="http://127.0.0.1:${PER_PORT}" DUMP_PATH="${WORK}/raw_personal.jsonl" \
  cargo run -q -p chatsvc --example personal_conversation_rows_probe >/dev/null
python3 -I "${DEV}/cdp_eval.py" "${ORG_PORT}" "${DEV}/teams_web_chat_ids.js" \
  | jq -r '.items[].id' > "${WORK}/web_org_ids.txt"
sqlite3 -readonly "${DB}" "select id from conversations where account_id='teams:org:${ORG_SLOT}'" > "${WORK}/hub_org_ids.txt"
sqlite3 -readonly "${DB}" "select id from conversations where account_id='teams:personal:${PER_SLOT}'" > "${WORK}/hub_personal_ids.txt"
echo "work files: ${WORK}" >&2
python3 -I "${DEV}/teams_list_parity.py" "${WORK}"
