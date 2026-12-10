#!/usr/bin/env bash
# Setzt das Screenshot-Profil auf den fiktiven Seed zurück (löscht nur profile/).
#   ./reseed.sh
# Der Seeder ist Workspace-Mitglied (tools/screenshot-profile/seeder) und baut gegen die
# Crates dieses Checkouts. Er läuft im Jail und schreibt über die echte Store-API.
set -euo pipefail
export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"
HERE="$(cd "$(dirname "$0")" && pwd)"
[[ -f "${HERE}/seed-assets/avatars/anna.png" ]] || "${HERE}/lib/make-avatars.sh" >/dev/null
SEEDER="$("${HERE}/lib/build.sh" xbabel-screenshot-seeder)"
rm -rf "${HERE}/profile"
export TZ=Europe/Zurich
"${HERE}/lib/jail.sh" "${SEEDER}" "${HERE}/seed-assets"
