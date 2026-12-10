#!/usr/bin/env bash
# Baut ein Paket dieses Checkouts für das Screenshot-Profil.
#   lib/build.sh <cargo-paket>      # z. B. xbabel-app, xbabel-screenshot-seeder
# Ziel: CARGO_TARGET_DIR, sonst tools/screenshot-profile/target (von git ignoriert).
# Nimmt das maschinenweite Cargo-Schloss des Repos (scripts/lib/cargo-lock.sh).
set -euo pipefail
export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
REPO="$(cd "${HERE}/../.." && pwd)"
# shellcheck source=../../../scripts/lib/cargo-lock.sh
source "${REPO}/scripts/lib/cargo-lock.sh"
xbabel_cargo_lock screenshot-profile
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-${HERE}/target}"
cargo build --locked --quiet --manifest-path "${REPO}/Cargo.toml" -p "${1:?cargo package}"
echo "${CARGO_TARGET_DIR}/debug/${1}"
