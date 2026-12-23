#!/usr/bin/env bash
# Zweck: Deterministisches Briefing aus dem Inventar nach XDG-State schreiben.
# Aufruf: ./scripts/upstream-briefing.sh --inventory <tsv> --ledger <file> --state-dir <dir>
# Kontext: Der Tageslauf schreibt nur das Briefing. Cherry-Pick erst nach einem Ja.
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

inventory=""
ledger=""
state_dir=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --inventory)
      inventory="${2:?--inventory needs a path}"
      shift 2
      ;;
    --ledger)
      ledger="${2:?--ledger needs a path}"
      shift 2
      ;;
    --state-dir)
      state_dir="${2:?--state-dir needs a path}"
      shift 2
      ;;
    *)
      echo "unknown argument: $1" >&2
      exit 2
      ;;
  esac
done

ROOT="$(cd "$(dirname "$0")/.." && pwd)"

if [[ -z "$ledger" ]]; then
  ledger="$ROOT/vendor/teams-engine/UPSTREAM_LEDGER.md"
fi
if [[ -z "$state_dir" ]]; then
  state_dir="${XDG_STATE_HOME:-$HOME/.local/state}/xbabel/upstream-sync"
fi

if [[ -z "$inventory" ]]; then
  echo "usage: $0 --inventory <tsv> [--ledger <file>] [--state-dir <dir>]" >&2
  exit 2
fi

if [[ ! -f "$inventory" ]]; then
  echo "inventory missing: $inventory" >&2
  exit 1
fi

mkdir -p "$state_dir"
briefing="$state_dir/briefing.md"

is_security_subject() {
  local subject="$1"
  grep -E -i -q 'security|token|advisor|cve|ghsa|denial-of-service' <<<"$subject"
}

rank_for() {
  local subject="$1" vendored="$2"
  if is_security_subject "$subject"; then
    printf '1'
  elif [[ "$vendored" == "vendored" ]]; then
    printf '2'
  elif [[ "$vendored" == "browser" ]]; then
    printf '3'
  elif [[ "$vendored" == "call-ui" ]]; then
    printf '4'
  elif [[ "$vendored" == "chat-ui" ]]; then
    printf '5'
  else
    printf '6'
  fi
}

sorted="$(mktemp)"
trap 'rm -f "$sorted"' EXIT

while IFS=$'\t' read -r sha subject vendored decision paths; do
  [[ -n "${sha:-}" ]] || continue
  rank="$(rank_for "$subject" "$vendored")"
  printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$rank" "$sha" "$subject" "$vendored" "$decision" "$paths"
done <"$inventory" | sort -t $'\t' -k1,1 -s >"$sorted"

{
  echo "# Upstream library daily briefing"
  echo
  echo "Cherry-pick starts only after a yes. This file is a proposal."
  echo
  echo "## Take candidates"
  echo
  while IFS=$'\t' read -r rank sha subject vendored decision paths; do
    [[ -n "${sha:-}" ]] || continue
    printf -- '- `%s` %s (%s, %s) %s\n' "$sha" "$subject" "$vendored" "$decision" "$paths"
  done <"$sorted"
} >"$briefing"
