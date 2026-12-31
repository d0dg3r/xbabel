#!/usr/bin/env bash
# Runs the probe on its own X server and session bus, so no real window or screen reader is touched.
set -euo pipefail
cd "$(dirname "$0")"
bin=$(cargo build --message-format json | python3 -c '
import json, sys
rows = [json.loads(line) for line in sys.stdin]
print([row["executable"] for row in rows if row.get("executable")][-1])')
export BIN="$bin"
# The launcher otherwise wants dbus-broker, which needs the systemd of a real session.
export ATSPI_DBUS_IMPLEMENTATION=dbus-daemon
env -u WAYLAND_DISPLAY timeout 50 xvfb-run -a dbus-run-session -- bash -c '
  gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus \
    --method org.freedesktop.DBus.Properties.Set org.a11y.Status IsEnabled "<true>" >/dev/null
  gdbus call --session --dest org.a11y.Bus --object-path /org/a11y/bus \
    --method org.freedesktop.DBus.Properties.Set org.a11y.Status ScreenReaderEnabled "<true>" >/dev/null
  "$BIN" & app=$!
  python3 read.py
  kill $app'
