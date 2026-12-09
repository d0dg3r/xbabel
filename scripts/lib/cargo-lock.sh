#!/usr/bin/env bash
# Maschinenweites Schloss mit Bahnen: höchstens XBABEL_CARGO_LANES xbabel-Cargo-Läufe
# (Gate oder einzelner Test) gleichzeitig, Standard 2.
# Warum zwei: Der rustc-Wrapper (~/.local/bin/xbabel-sccache) deckelt die Compiler
# ohnehin auf 20; die CPU kann nicht überbucht werden. Mit nur einer Bahn wartete ein
# kurzer Rot/Grün-Zyklus minutenlang hinter dem Quality-Gate einer anderen Session.
# Bahn 1 ist die alte Schlossdatei, damit Skripte älterer Branches mitsperren.
# XBABEL_CARGO_LOCK_FILE überschreibt den Pfad, damit der Test nicht den echten Lauf blockiert.
# Das Schloss liegt auf Dateideskriptor 9.
xbabel_cargo_lock() {
  local label="${1:?label required}"
  local base="${XBABEL_CARGO_LOCK_FILE:-${XDG_RUNTIME_DIR:-/tmp}/xbabel-cargo.${UID}.lock}"
  local lanes="${XBABEL_CARGO_LANES:-2}" lane file waited=0
  mkdir -p "$(dirname "$base")"

  while true; do
    for ((lane = 1; lane <= lanes; lane++)); do
      file="$base"
      [[ "$lane" -gt 1 ]] && file="${base}.${lane}"
      exec 9>"$file"
      if flock -n 9; then
        return 0
      fi
      exec 9>&-
    done
    if [[ "$waited" -eq 0 ]]; then
      echo "[${label}] warte: alle ${lanes} xbabel-Cargo-Bahnen belegt (${base})" >&2
      waited=1
    fi
    sleep 0.3
  done
}
