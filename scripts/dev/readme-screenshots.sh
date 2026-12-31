#!/usr/bin/env bash
# Zweck: Macht die README-Bilder neu, ohne den Desktop des Nutzers: englischer Seed im
# Screenshot-Profil, Hub auf Englisch in einem headless sway in der Namespace-Jail, ein Bild
# pro Bildschirm (1600×1000, mit oxipng komprimiert) nach docs/screenshots/.
# Aufruf: ./scripts/dev/readme-screenshots.sh
#   XBABEL_APP=<pfad>   schon gebaute xbabel-app (mit Feature screenshot-fixtures) nehmen;
#                       sonst baut lib/build.sh sie mit dem Feature nach
#                       tools/screenshot-profile/target, nie ins Workspace-target/
#   SWAY / SWAYMSG / GRIM / OXIPNG   andere Programmpfade (der Test setzt sie auf fehlende)
# Kontext: docs/specs/readme-screenshots, tools/screenshot-profile/README.md. Kein
# Host-Wayland-Socket, kein wtype, kein Fokuswechsel, kein Netz, kein echtes Profil.
# Die Bilder werden nie von Hand bearbeitet: dieses Skript ist ihre einzige Quelle.
set -euo pipefail
export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

HERE="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "${HERE}/../.." && pwd)"
PROFILE_DIR="${REPO}/tools/screenshot-profile"
OUT_DIR="${REPO}/docs/screenshots"

# --- Werkzeuge: fehlt eins, eine Zeile und Schluss (vor Build und Seed) ---
export SWAY="${SWAY:-sway}" SWAYMSG="${SWAYMSG:-swaymsg}" GRIM="${GRIM:-grim}" OXIPNG="${OXIPNG:-oxipng}"
for tool in "${SWAY}" "${SWAYMSG}" "${GRIM}" "${OXIPNG}" unshare dbus-run-session gnome-keyring-daemon python3; do
  command -v "${tool}" >/dev/null 2>&1 || {
    echo "readme-screenshots: ${tool} not found (needs sway, grim, oxipng and the jail tools of tools/screenshot-profile)" >&2
    exit 1
  }
done

# Eine laufende Jail dieses Checkouts teilt sich profile/: der Neu-Seed würde sie zerschiessen.
if pgrep -f "^unshare --user --map-root-user --net --mount --pid --fork --mount-proc -- ${PROFILE_DIR}/lib/jail.sh" >/dev/null; then
  echo "readme-screenshots: a screenshot jail of this checkout is running; end it with tools/screenshot-profile/stop.sh" >&2
  exit 1
fi

# --- Build einmal, Seed einmal (englisch) ---
# Die Dev-Fixtures (Feature screenshot-fixtures) machen chat-open, call-cockpit, palette und
# die feste Kalender-Uhr von calendar-week; lib/build.sh legt diesen Build nur ins Profil-target/.
APP="${XBABEL_APP:-$("${PROFILE_DIR}/lib/build.sh" xbabel-app screenshot-fixtures)}"
"${PROFILE_DIR}/reseed.sh" en

# --- Bilder: Name | Startbereich (XBABEL_LAUNCH) | Bildschirmzustand (XBABEL_SCREEN) ---
# calendar-week: Wochenansicht mit der Kalender-Uhr auf 12:00 des Tages, damit das Raster
# bei jedem Lauf gleich weit gescrollt öffnet. chat-open / call-cockpit: Dev-Fixtures.
PICTURES=(
  "today|today|"
  "calendar-week|calendar|calendar-week"
  "chat-open|chats|chat-open"
  "call-cockpit|today|call-cockpit"
  "palette|today|palette"
  "people|personen|personen"
  "drafts|drafts|drafts-preview"
)
mkdir -p "${OUT_DIR}"
for row in "${PICTURES[@]}"; do
  IFS='|' read -r name launch screen <<<"${row}"
  echo "[$(date +%H:%M:%S)] ${name}" >&2
  env -u XBABEL_SCREEN XBABEL_APP="${APP}" XBABEL_LAUNCH="${launch}" \
    ${screen:+XBABEL_SCREEN="${screen}"} XBABEL_CAPTURE="${OUT_DIR}/${name}.png" \
    "${PROFILE_DIR}/run.sh" en
done
echo "[$(date +%H:%M:%S)] done: ${OUT_DIR}" >&2
