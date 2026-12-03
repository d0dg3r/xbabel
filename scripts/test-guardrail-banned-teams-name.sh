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

adr_dir="$ROOT/docs/adr"
if [[ -d "$adr_dir" ]]; then
  if teams_engine_name_ban_hits "$ROOT" | grep -q 'docs/adr/'; then
    echo "docs/adr must be allowlisted but full-tree scan reported hits under docs/adr" >&2
    exit 1
  fi
fi

# Build artefact trees (e.g. alternate CARGO_TARGET_DIR) may cite stale upstream paths in depfiles.
build_root="$tmpdir/build-artefacts-only"
build_dir="$build_root/target-settings-studio-03/debug/build/fixture"
mkdir -p "$build_dir"
printf '%s\n' '/home/example/rusty-teams/vendor/webrtc-sys/build.rs' >"$build_dir/webrtc_sys.d"

if teams_engine_name_ban_hits "$build_root" | grep -q .; then
  echo "target-*/ build dirs must be excluded but scan reported hits:" >&2
  teams_engine_name_ban_hits "$build_root" >&2
  exit 1
fi

echo "[test-guardrail-banned-teams-name] OK"