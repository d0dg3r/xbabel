#!/usr/bin/env bash
# Screenshot jail for xbabel: run a command with NO network, NO real profile, NO real secrets.
#
#   lib/jail.sh <command> [args...]
#
# Layers (outer to inner):
#   1. unshare --user --map-root-user --net --mount --pid --fork --mount-proc
#      own network namespace (only `lo`), own mount namespace, own PID namespace (everything
#      dies with the command).
#   2. As namespace-root: bring `lo` up, hide the host resolver (systemd-resolved socket),
#      tmpfs over the real xbabel dirs and the real keyrings, bind the Wayland socket into
#      the profile runtime dir, then tmpfs over /run/user/<uid> (real D-Bus session bus,
#      real gnome-keyring control socket, everything else there becomes invisible).
#   3. Nested userns maps back to the normal uid, XDG_* point into profile/, proxies unset.
#   4. dbus-run-session: a private session bus; inside it a private gnome-keyring whose
#      files live in profile/data/keyrings (seed password, fictional secrets only).
#   5. fake_dav.py on 127.0.0.1:8765 serves the seeded CardDAV/CalDAV/ICS/RSS sources.
#
# JAIL_HEADLESS=1 (readme-screenshots.sh): no host Wayland socket at all; WAYLAND_DISPLAY is
# unset, so only a compositor started inside the jail (headless sway) can show a window.
set -euo pipefail
export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PROFILE="${HERE}/profile"
STAGE="${JAIL_STAGE:-outer}"
HOST_UID="${JAIL_HOST_UID:-$(id -u)}"
HOST_RUNTIME="${JAIL_HOST_RUNTIME:-${XDG_RUNTIME_DIR:-/run/user/${HOST_UID}}}"
HOST_WAYLAND="${JAIL_HOST_WAYLAND:-${WAYLAND_DISPLAY:-wayland-1}}"
HEADLESS="${JAIL_HEADLESS:-0}"
DAV_PORT=8765

case "${STAGE}" in
outer)
  command -v unshare >/dev/null || { echo "jail: unshare missing — refusing to run" >&2; exit 1; }
  mkdir -p "${PROFILE}"/{config,data,cache,runtime,dav}
  chmod 700 "${PROFILE}/runtime"
  # Headless: sockets and locks of an earlier run (bind target, headless sway) must not
  # survive, or the jail's compositor would find a "wayland-0" that is not its own.
  if [[ "${HEADLESS}" == 1 ]]; then
    rm -f "${PROFILE}/runtime"/wayland-* "${PROFILE}/runtime"/sway-ipc.*
  fi
  exec env JAIL_STAGE=root JAIL_HOST_UID="${HOST_UID}" JAIL_HOST_RUNTIME="${HOST_RUNTIME}" \
    JAIL_HOST_WAYLAND="${HOST_WAYLAND}" \
    unshare --user --map-root-user --net --mount --pid --fork --mount-proc -- \
    "${BASH_SOURCE[0]}" "$@"
  ;;
root)
  ip link set lo up
  # Host DNS goes through resolved's unix socket (a path, reachable across netns): hide it.
  for dir in /run/systemd/resolve /run/nscd; do
    [[ -d "${dir}" ]] && mount -t tmpfs -o mode=755 tmpfs "${dir}"
  done
  # Real xbabel profile and real keyrings: invisible inside the jail.
  for dir in "${HOME}/.config/xbabel" "${HOME}/.local/share/xbabel" "${HOME}/.cache/xbabel" \
    "${HOME}/.local/share/keyrings"; do
    [[ -d "${dir}" ]] && mount -t tmpfs -o mode=700 tmpfs "${dir}"
  done
  # Keep only the Wayland display socket from the real runtime dir (never when headless).
  if [[ "${HEADLESS}" != 1 && -S "${HOST_RUNTIME}/${HOST_WAYLAND}" ]]; then
    : >"${PROFILE}/runtime/wayland-0"
    mount --bind "${HOST_RUNTIME}/${HOST_WAYLAND}" "${PROFILE}/runtime/wayland-0"
  fi
  # The profile runtime dir takes the place of the real one. That hides the real D-Bus bus
  # and keyring socket, and keeps socket paths short: a checkout deep in the tree pushes
  # profile/runtime/keyring/control past the 108-byte unix socket limit.
  mount --rbind "${PROFILE}/runtime" "${HOST_RUNTIME}"
  exec env JAIL_STAGE=user unshare --user --map-user="${HOST_UID}" --map-group="${HOST_UID}" -- \
    "${BASH_SOURCE[0]}" "$@"
  ;;
user)
  unset DBUS_SESSION_BUS_ADDRESS GNOME_KEYRING_CONTROL SSH_AUTH_SOCK GPG_AGENT_INFO DISPLAY \
    http_proxy https_proxy HTTP_PROXY HTTPS_PROXY all_proxy ALL_PROXY no_proxy NO_PROXY \
    HYPRLAND_INSTANCE_SIGNATURE
  export XDG_CONFIG_HOME="${PROFILE}/config"
  export XDG_DATA_HOME="${PROFILE}/data"
  export XDG_CACHE_HOME="${PROFILE}/cache"
  export XDG_RUNTIME_DIR="${JAIL_HOST_RUNTIME}"
  if [[ "${HEADLESS}" == 1 ]]; then
    unset WAYLAND_DISPLAY SWAYSOCK
  else
    export WAYLAND_DISPLAY=wayland-0
  fi
  export SEED_PROFILE_ROOT="${PROFILE}"
  python3 -I "${HERE}/lib/fake_dav.py" "${PROFILE}/dav" "${DAV_PORT}" 2>"${PROFILE}/fake_dav.log" &
  for _ in $(seq 1 50); do
    (exec 3<>"/dev/tcp/127.0.0.1/${DAV_PORT}") 2>/dev/null && break
    sleep 0.1
  done
  exec env JAIL_STAGE=bus dbus-run-session -- "${BASH_SOURCE[0]}" "$@"
  ;;
bus)
  # Sockets of an earlier jail (reseed, crash) survive in the profile's runtime dir; a stale
  # control socket makes the new keyring fail with "Address already in use".
  rm -rf "${XDG_RUNTIME_DIR}/keyring"
  mkdir -p -m 700 "${XDG_RUNTIME_DIR}/keyring"; chmod 700 "${XDG_RUNTIME_DIR}/keyring"
  eval "$(printf 'seed-keyring-password' | gnome-keyring-daemon --unlock --components=secrets \
    --control-directory="${XDG_RUNTIME_DIR}/keyring")"
  export GNOME_KEYRING_CONTROL
  exec "$@"
  ;;
esac
