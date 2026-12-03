#!/usr/bin/env bash
# Deterministic allowlist seam: a banned string outside allowlist must be reported.
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck source=scripts/lib/teams-engine-name-ban.sh
source "$ROOT/scripts/lib/teams-engine-name-ban.sh"

tmpdir="$(mktemp -d)"
trap 'rm -rf "$tmpdir"' EXIT

fixture="$tmpdir/forbidden-marker.txt"
printf '%s\n' 'marker: rusty-teams' >"$fixture"

hits="$(teams_engine_name_ban_hits "$tmpdir")"
if [[ -z "$hits" ]]; then
  echo "expected scan to find banned string in fixture" >&2
  exit 1
fi

if ! grep -q "$fixture" <<<"$hits"; then
  echo "scan hits did not include fixture path:" >&2
  echo "$hits" >&2
  exit 1
fi

adr_sample="$ROOT/docs/adr/0018-teams-provider-from-rusty-teams.md"
if [[ -f "$adr_sample" ]]; then
  if teams_engine_name_ban_hits "$ROOT/docs/adr" | grep -q .; then
    echo "docs/adr must be allowlisted but scan reported hits" >&2
    exit 1
  fi
fi

echo "[test-guardrail-banned-teams-name] OK"