#!/usr/bin/env bash
# DEBUG throwaway: compare Teams' own conversation store with xbabel's stored list per account.
# Red (exit 1) while any chat-like Teams conversation is missing from xbabel or has no name there.
set -euo pipefail
cd "$(dirname "$0")"

db="${XBABEL_DB:-$HOME/.local/share/xbabel/hub.sqlite}"
port_for() {
  ps -eo args | grep -F "profiles/stage/$1" | grep -o 'remote-debugging-port=[0-9]*' | head -1 | cut -d= -f2
}

org_port="$(port_for teams-org-)"
personal_port="$(port_for teams-personal-)"

node cdp-eval.mjs "$org_port" conversations.js >/tmp/xbabel-census-org.json
node cdp-eval.mjs "$personal_port" conversations.js >/tmp/xbabel-census-personal.json
sqlite3 -json "$db" "SELECT id, context, kind, title <> '' AS named FROM conversations" >/tmp/xbabel-census-hub.json

python3 compare.py /tmp/xbabel-census-org.json /tmp/xbabel-census-personal.json /tmp/xbabel-census-hub.json
