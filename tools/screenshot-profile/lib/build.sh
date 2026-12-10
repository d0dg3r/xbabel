#!/usr/bin/env bash
# Baut ein Paket dieses Checkouts für das Screenshot-Profil.
#   lib/build.sh <cargo-paket> [feature]   # z. B. xbabel-app, xbabel-screenshot-seeder,
#                                          #       xbabel-app screenshot-fixtures
# Ziel ohne Feature: CARGO_TARGET_DIR, sonst tools/screenshot-profile/target (von git ignoriert).
# Mit Feature immer tools/screenshot-profile/target: ein Fixture-Build darf nie das Programm im
# Workspace-target/ oder in target-shared/<branch> ersetzen, das jemand als normalen Build startet.
# Nimmt das maschinenweite Cargo-Schloss des Repos (scripts/lib/cargo-lock.sh).
set -euo pipefail
export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
REPO="$(cd "${HERE}/../.." && pwd)"
# shellcheck source=../../../scripts/lib/cargo-lock.sh
source "${REPO}/scripts/lib/cargo-lock.sh"
xbabel_cargo_lock screenshot-profile
PACKAGE="${1:?cargo package}"
FEATURE="${2:-}"
FEATURES=()
if [[ -n "${FEATURE}" ]]; then
  export CARGO_TARGET_DIR="${HERE}/target"
  FEATURES=(--features "${FEATURE}")
else
  export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-${HERE}/target}"
fi
cargo build --locked --quiet --manifest-path "${REPO}/Cargo.toml" -p "${PACKAGE}" "${FEATURES[@]}"
echo "${CARGO_TARGET_DIR}/debug/${PACKAGE}"
