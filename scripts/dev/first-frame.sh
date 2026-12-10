#!/usr/bin/env bash
# Start bis erster Frame: Zeit vom Prozessstart von xbabel-app bis zur ersten
# xbabel-frame-probe-Zeile (frame_probe.rs), mehrere Läufe hintereinander.
# Aufruf: scripts/dev/first-frame.sh <label> <pfad/xbabel-app> [läufe, Standard 3]
# Kontext: läuft gegen die echte Konfiguration und Accounts; beendet die App samt
# Teams-Chromium nach jedem Lauf über ihre Prozessgruppe. Siehe docs/agents/frame-budget.md.
set -uo pipefail
label="${1:?label}"; app="${2:?pfad zur app}"; runs="${3:-3}"

app="$(readlink -f "$app")"

# PIDs der Prozesse, deren Programm genau dieses Binary ist (nicht dieses Skript,
# dessen Befehlszeile den Pfad auch enthält).
app_pids() {
  local p
  for p in $(pgrep -x xbabel-app); do
    [[ "$(readlink -f "/proc/$p/exe" 2>/dev/null)" == "$app" ]] && echo "$p"
  done
}

stop_app() {
  local p pgid
  for p in $(app_pids); do
    pgid="$(ps -o pgid= -p "$p" 2>/dev/null | tr -d ' ')"
    [[ -n "$pgid" && "$pgid" != "$(ps -o pgid= -p $$ | tr -d ' ')" ]] && kill -TERM -- "-$pgid" 2>/dev/null
  done
  for _ in $(seq 1 40); do [[ -z "$(app_pids)" ]] && return 0; sleep 0.25; done
  for p in $(app_pids); do
    pgid="$(ps -o pgid= -p "$p" 2>/dev/null | tr -d ' ')"
    [[ -n "$pgid" && "$pgid" != "$(ps -o pgid= -p $$ | tr -d ' ')" ]] && kill -KILL -- "-$pgid" 2>/dev/null
  done
}

if pgrep -x xbabel-app >/dev/null; then
  echo "Es läuft schon eine xbabel-App, erst beenden:" >&2
  ps -o pid=,args= -p "$(pgrep -x xbabel-app | paste -sd,)" >&2
  exit 1
fi

for i in $(seq 1 "$runs"); do
  log="$(mktemp -t xbabel-first-frame.XXXXXX)"
  start=$(date +%s%N)
  # Eigene Sitzung (setsid), damit die App samt Teams-Chromium eine Prozessgruppe ist.
  XBABEL_FRAME_PROBE=3 setsid "$app" >/dev/null 2>"$log" &
  ms=""
  for _ in $(seq 1 1200); do              # höchstens 60 s
    if grep -q xbabel-frame-probe "$log"; then
      ms=$(( ($(date +%s%N) - start) / 1000000 )); break
    fi
    sleep 0.05
  done
  echo "${label} Lauf ${i}: erster Frame nach ${ms:-über 60000} ms"
  stop_app
  rm -f "$log"
  sleep 5
done
