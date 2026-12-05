#!/usr/bin/env bash
# Maschinenweites Schloss: nur ein xbabel-Cargo (Gate oder einzelner Test) gleichzeitig.
# XBABEL_CARGO_LOCK_FILE überschreibt den Pfad, damit der Test nicht den echten Lauf blockiert.
xbabel_cargo_lock() {
  local label="${1:?label required}"
  local lock_file="${XBABEL_CARGO_LOCK_FILE:-${XDG_RUNTIME_DIR:-/tmp}/xbabel-cargo.${UID}.lock}"
  mkdir -p "$(dirname "$lock_file")"
  exec 9>"$lock_file"
  if ! flock -n 9; then
    echo "[${label}] warte auf anderen xbabel-Cargo (${lock_file})" >&2
    flock 9
  fi
}
