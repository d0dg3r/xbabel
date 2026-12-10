#!/usr/bin/env bash
# Läuft IN der Jail (JAIL_HEADLESS=1): startet einen headless sway mit einem Ausgang
# 1600×1000, Skalierung 1, ohne Fensterrahmen, darin die Hub, wartet bis das Bild ruht,
# nimmt den Ausgang mit grim auf und komprimiert mit oxipng.
#   lib/headless-capture.sh <ziel.png> <app> [app args...]
# Aufrufer: run.sh mit XBABEL_CAPTURE=<ziel.png> (scripts/dev/readme-screenshots.sh).
# Kontext: Der Desktop des Nutzers bleibt unberührt: die Jail hat keinen Host-Wayland-Socket,
# kein wtype, kein Fokuswechsel. Endet dieses Skript, endet die Jail samt allem darin.
set -euo pipefail
export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

OUT="${1:?ziel.png}"; shift
SWAY="${SWAY:-sway}"; SWAYMSG="${SWAYMSG:-swaymsg}"
GRIM="${GRIM:-grim}"; OXIPNG="${OXIPNG:-oxipng}"
WIDTH=1600; HEIGHT=1000
WORK="${SEED_PROFILE_ROOT:?nur in der Jail}/capture"
rm -rf "${WORK}"; mkdir -p "${WORK}"

log() { echo "[headless-capture] $*" >&2; }

# --- sway: nur headless-Backend, kein libinput, kein Xwayland, keine Rahmen ---
cat >"${WORK}/sway.conf" <<EOF
output HEADLESS-1 resolution ${WIDTH}x${HEIGHT} scale 1 position 0 0
default_border none
default_floating_border none
hide_edge_borders both
focus_follows_mouse no
xwayland disable
swaybg_command -
for_window [all] border none
EOF
WLR_BACKENDS=headless WLR_HEADLESS_OUTPUTS=1 WLR_LIBINPUT_NO_DEVICES=1 \
  "${SWAY}" -c "${WORK}/sway.conf" >"${WORK}/sway.log" 2>&1 &
sway_pid=$!

# Die Jail räumt wayland-* in XDG_RUNTIME_DIR vorher weg: der Wayland-Socket dort gehört
# diesem sway (libwayland wählt den Namen selbst, oft wayland-1).
display=""; SWAYSOCK=""
for _ in $(seq 1 100); do
  for sock in "${XDG_RUNTIME_DIR}"/wayland-*; do
    [[ -S "${sock}" ]] && display="${sock##*/}"
  done
  SWAYSOCK="$(compgen -G "${XDG_RUNTIME_DIR}/sway-ipc.*.sock" || true)"
  [[ -n "${display}" && -n "${SWAYSOCK}" ]] && break
  kill -0 "${sway_pid}" 2>/dev/null || { log "sway exited: $(tail -3 "${WORK}/sway.log")"; exit 1; }
  sleep 0.1
done
[[ -n "${display}" && -n "${SWAYSOCK}" ]] || { log "sway did not come up: $(tail -3 "${WORK}/sway.log")"; exit 1; }
export SWAYSOCK WAYLAND_DISPLAY="${display}"

# --- Hub starten und auf ihr Fenster warten ---
"$@" >"${WORK}/app.log" 2>&1 &
app_pid=$!
window_up() {
  "${SWAYMSG}" -t get_tree -r | python3 -I -c '
import json, sys
def views(n):
    if n.get("pid") and n.get("type") in ("con", "floating_con"):
        yield n
    for k in ("nodes", "floating_nodes"):
        for c in n.get(k, []):
            yield from views(c)
sys.exit(0 if any(True for _ in views(json.load(sys.stdin))) else 1)'
}
for _ in $(seq 1 600); do
  window_up && break
  kill -0 "${app_pid}" 2>/dev/null || { log "app exited: $(tail -3 "${WORK}/app.log")"; exit 1; }
  sleep 0.1
done
window_up || { log "no Hub window after 60 s"; exit 1; }

# --- Warten bis das Bild ruht: zwei gleiche Aufnahmen im Abstand von einer Sekunde ---
# (Sync gegen fake_dav, Avatare, Schriften). Höchstens 40 s, dann die letzte Aufnahme.
sleep 2
"${GRIM}" -t png "${WORK}/prev.png"
stable=0
for _ in $(seq 1 40); do
  sleep 1
  "${GRIM}" -t png "${WORK}/next.png"
  if cmp -s "${WORK}/prev.png" "${WORK}/next.png"; then stable=1; break; fi
  mv "${WORK}/next.png" "${WORK}/prev.png"
done
[[ "${stable}" == 1 ]] || log "picture did not settle within 40 s; keeping the last one"
[[ -f "${WORK}/next.png" ]] || cp "${WORK}/prev.png" "${WORK}/next.png"

# Größe aus dem PNG-Kopf (IHDR): genau der Ausgang, sonst kein Bild.
size="$(od -An -tu1 -j16 -N8 "${WORK}/next.png" | awk '{printf "%dx%d", $1*16777216+$2*65536+$3*256+$4, $5*16777216+$6*65536+$7*256+$8}')"
[[ "${size}" == "${WIDTH}x${HEIGHT}" ]] || { log "captured ${size}, expected ${WIDTH}x${HEIGHT}"; exit 1; }

"${OXIPNG}" --quiet --opt 4 --strip safe "${WORK}/next.png"
mv "${WORK}/next.png" "${OUT}"

kill "${app_pid}" "${sway_pid}" 2>/dev/null || true
