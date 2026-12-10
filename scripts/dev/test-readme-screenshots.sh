#!/usr/bin/env bash
# Zweck: Testet die Schutzlinien von readme-screenshots.sh ohne Bild zu machen.
#   1. Fehlt sway, swaymsg, grim oder oxipng, bricht das Skript mit genau einer Zeile ab
#      (Exit ≠ 0), bevor es baut oder das Profil anfasst.
#   2. Die Jail im Headless-Modus (JAIL_HEADLESS=1) sieht keinen Wayland-Socket des Hosts.
# Aufruf: ./scripts/dev/test-readme-screenshots.sh
# Kontext: docs/specs/readme-screenshots (Ticket 03). Braucht unshare (wie die Jail selbst).
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

HERE="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "${HERE}/../.." && pwd)"
SCRIPT="${HERE}/readme-screenshots.sh"
JAIL="${REPO}/tools/screenshot-profile/lib/jail.sh"

fail() { echo "[test-readme-screenshots] FAIL: $*" >&2; exit 1; }

# --- 1) Fehlendes Werkzeug: eine klare Zeile, Exit ≠ 0 ---
for var in SWAY SWAYMSG GRIM OXIPNG; do
  tool="$(tr '[:upper:]' '[:lower:]' <<<"${var}")"
  if err="$(env "${var}=/nonexistent/${tool}" "${SCRIPT}" 2>&1)"; then
    fail "missing ${tool} was accepted"
  fi
  [[ "$(wc -l <<<"${err}")" -eq 1 ]] || fail "missing ${tool}: not one line: ${err}"
  grep -q "${tool}" <<<"${err}" || fail "missing ${tool}: line does not name it: ${err}"
done

# --- 2) Headless-Jail: kein Host-Wayland-Socket, kein geerbtes WAYLAND_DISPLAY ---
seen="$(JAIL_HEADLESS=1 "${JAIL}" bash -c \
  'echo "display=${WAYLAND_DISPLAY:-unset}"; find "${XDG_RUNTIME_DIR}" -maxdepth 1 -name "wayland-*"')"
grep -qx 'display=unset' <<<"${seen}" || fail "headless jail inherits WAYLAND_DISPLAY: ${seen}"
if grep -q 'wayland-' <<<"${seen}"; then
  fail "headless jail sees a Wayland socket: ${seen}"
fi

echo "[test-readme-screenshots] OK"
