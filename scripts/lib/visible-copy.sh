#!/usr/bin/env bash
# Zweck: Visible-copy-Scan (CODING_STANDARDS.md «Visible copy») für check-agent-guardrails.sh.
# Aufruf: source scripts/lib/visible-copy.sh; visible_copy_violations <root>
# Kontext: Catalog-Strings im Hub-Controller zeigen keinen zusammengesetzten Glossar-Bezeichner
# (CamelCase-Kopfwort aus GLOSSARY.md, z. B. SpeedDial) und keine rohe Provider-Account-Id
# (provider:kind:n). Es gibt keine Ausnahmeliste: jeder Treffer ist ein Fehler.

# Zusammengesetzte Glossar-Kopfwörter (**CalendarSource**:) als ERE-Alternation.
visible_copy_terms() {
  local root="${1:?root}"
  sed -n -E 's/^\*\*([A-Z][a-z0-9]+([A-Z][a-z0-9]+)+)\*\*:.*/\1/p' "$root/GLOSSARY.md" \
    | LC_ALL=C sort -u | paste -sd'|' -
}

# Eine Zeile pro Treffer: «<pfad relativ zu root> "<literal>"», sortiert und eindeutig.
# Scope: nicht-Test-Quellen unter crates/xbabel-app/src/controller. Testdateien, alles ab
# #[cfg(test)], Kommentare und Entwickler-Meldungen (panic!/expect/assert/Log-Makros) zählen nicht.
visible_copy_hits() {
  local root="${1:?root}"
  local terms
  terms="$(visible_copy_terms "$root")"
  [[ -n "$terms" ]] || terms='NoGlossaryTermsFound'
  local dir="$root/crates/xbabel-app/src/controller"
  [[ -d "$dir" ]] || return 0
  # awk-Programm in einfachen Anführungszeichen: $0/$1 sind awk-Felder, keine Shell-Variablen.
  # shellcheck disable=SC2016
  (
    cd "$root"
    find crates/xbabel-app/src/controller -name '*.rs' \
      -not -path '*_tests/*' -not -path '*/tests/*' \
      -not -name '*_tests.rs' -not -name 'tests.rs' -print0 \
      | LC_ALL=C sort -z \
      | xargs -0 -r awk -v terms="$terms" '
          FNR == 1 { skip = 0 }
          skip { next }
          /#\[cfg\(test\)\]/ { skip = 1; next }
          /^[[:space:]]*\/\// { next }
          /panic!|unreachable!|todo!|expect\(|assert|(trace|debug|info|warn|error)!\(|tracing::|log::/ { next }
          {
            line = $0
            while (match(line, /"([^"\\]|\\.)*"/)) {
              lit = substr(line, RSTART, RLENGTH)
              line = substr(line, RSTART + RLENGTH)
              body = substr(lit, 2, length(lit) - 2)
              if (body ~ ("(^|[^A-Za-z])(" terms ")s?([^A-Za-z]|$)") \
                  || body ~ /(^|[^A-Za-z0-9_])[a-z][a-z0-9_-]*:[a-z][a-z0-9_-]*:[0-9]+([^0-9]|$)/) {
                print FILENAME " " lit
              }
            }
          }'
  ) | LC_ALL=C sort -u
}

# Druckt jeden Treffer; Exit 1, sobald es einen gibt.
visible_copy_violations() {
  local root="${1:?root}"
  local hits
  hits="$(visible_copy_hits "$root")"
  if [[ -n "$hits" ]]; then
    echo "Catalog string shows a compound glossary identifier or a raw id (use plain words):"
    printf '%s\n' "$hits"
    return 1
  fi
}
