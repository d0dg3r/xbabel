#!/usr/bin/env bash
# Zweck: Nach einem Ja neue Upstream-SHAs als pending in den Ledger schreiben.
# Aufruf: ./scripts/upstream-ledger-pending.sh --ledger <file> --sha <sha> --subject <text>
# Kontext: Der Tageslauf ruft dieses Skript nicht auf.
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

ledger=""
sha=""
subject=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --ledger)
      ledger="${2:?--ledger needs a path}"
      shift 2
      ;;
    --sha)
      sha="${2:?--sha needs a SHA}"
      shift 2
      ;;
    --subject)
      subject="${2:?--subject needs a subject}"
      shift 2
      ;;
    *)
      echo "unknown argument: $1" >&2
      exit 2
      ;;
  esac
done

if [[ -z "$ledger" || -z "$sha" || -z "$subject" ]]; then
  echo "usage: $0 --ledger <file> --sha <sha> --subject <text>" >&2
  exit 2
fi

if [[ ! -f "$ledger" ]]; then
  echo "ledger missing: $ledger" >&2
  exit 1
fi

short="${sha:0:8}"
if grep -q "| \`${short}\` |" "$ledger"; then
  exit 0
fi

printf '| `%s` | %s | — | pending | awaiting take |\n' "$short" "$subject" >>"$ledger"
