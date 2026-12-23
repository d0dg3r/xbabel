#!/usr/bin/env bash
# Zweck: Inventar und Briefing in einem Lauf. Kein Cherry-Pick, kein Ledger-Schreiben.
# Aufruf: ./scripts/upstream-daily-sync.sh [--repo <dir>] [--cursor-file <file>]
#         [--ledger <file>] [--state-dir <dir>] [--cache <dir>] [--readme <file>]
# Kontext: systemd-User-Timer und manueller Tageslauf.
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
repo=""
cursor_file=""
ledger=""
state_dir=""
cache=""
readme=""
url=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --repo) repo="${2:?}"; shift 2 ;;
    --cursor-file) cursor_file="${2:?}"; shift 2 ;;
    --ledger) ledger="${2:?}"; shift 2 ;;
    --state-dir) state_dir="${2:?}"; shift 2 ;;
    --cache) cache="${2:?}"; shift 2 ;;
    --readme) readme="${2:?}"; shift 2 ;;
    --url) url="${2:?}"; shift 2 ;;
    *)
      echo "unknown argument: $1" >&2
      exit 2
      ;;
  esac
done

if [[ -z "$state_dir" ]]; then
  state_dir="${XDG_STATE_HOME:-$HOME/.local/state}/xbabel/upstream-sync"
fi
if [[ -z "$ledger" ]]; then
  ledger="$ROOT/vendor/teams-engine/UPSTREAM_LEDGER.md"
fi

mkdir -p "$state_dir"
inventory_file="$state_dir/inventory.tsv"
inventory_tmp="$state_dir/inventory.tsv.tmp"

inv_args=()
[[ -n "$repo" ]] && inv_args+=(--repo "$repo")
[[ -n "$cursor_file" ]] && inv_args+=(--cursor-file "$cursor_file")
[[ -n "$ledger" ]] && inv_args+=(--ledger "$ledger")
[[ -n "$cache" ]] && inv_args+=(--cache "$cache")
[[ -n "$readme" ]] && inv_args+=(--readme "$readme")
[[ -n "$url" ]] && inv_args+=(--url "$url")

if ! "$ROOT/scripts/upstream-inventory.sh" "${inv_args[@]}" >"$inventory_tmp"; then
  rm -f "$inventory_tmp"
  echo "inventory failed; previous briefing left in place" >&2
  exit 1
fi
mv "$inventory_tmp" "$inventory_file"

"$ROOT/scripts/upstream-briefing.sh" \
  --inventory "$inventory_file" \
  --ledger "$ledger" \
  --state-dir "$state_dir"
