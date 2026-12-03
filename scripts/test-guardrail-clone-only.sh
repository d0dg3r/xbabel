#!/usr/bin/env bash
# Deterministic clone-only seam: living docs must not instruct a sibling Teams library checkout.
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck source=scripts/lib/teams-engine-clone-only.sh
source "$ROOT/scripts/lib/teams-engine-clone-only.sh"

tmpdir="$(mktemp -d)"
trap 'rm -rf "$tmpdir"' EXIT

fixture="$tmpdir/forbidden-onboarding.md"
external_path=$(printf '%s' 'example-org/teams-engine')
printf '%s\n' "clone ${external_path} beside xbabel" >"$fixture"

hits="$(teams_engine_clone_only_hits "$tmpdir")"
if [[ -z "$hits" ]]; then
  echo "expected scan to find sibling-checkout instruction in fixture" >&2
  exit 1
fi

if ! grep -q "$fixture" <<<"$hits"; then
  echo "scan hits did not include fixture path:" >&2
  echo "$hits" >&2
  exit 1
fi

if teams_engine_clone_only_hits "$ROOT/docs/adr" | grep -q .; then
  echo "docs/adr must be allowlisted but scan reported hits" >&2
  exit 1
fi

echo "[test-guardrail-clone-only] OK"