#!/usr/bin/env bash
# Beendet jede laufende Screenshot-Jail-Instanz. Killt nur PID 1 des Jail-PID-Namespace;
# der Kernel räumt danach alles darin ab (App, Chromium, dbus, Keyring, fake_dav).
set -euo pipefail
export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"
HERE="$(cd "$(dirname "$0")" && pwd)"
for pid in $(pgrep -f "^unshare --user --map-root-user --net --mount --pid --fork --mount-proc -- ${HERE}/lib/jail.sh" || true); do
  pkill -KILL -P "${pid}" || true
  echo "stopped jail ${pid}"
done
