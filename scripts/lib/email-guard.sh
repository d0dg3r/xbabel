#!/usr/bin/env bash
# Zweck: E-Mail-Guardrail (ADR-0037, docs/specs/public-release). Gibt jede E-Mail-Adresse
#        in einer getrackten Textdatei aus (vendor/ eingeschlossen), deren Domain nicht
#        erfunden ist. Erlaubt: example.com / example.org / example.net (+ Subdomains),
#        users.noreply.github.com und die Einträge der Allowlist. Leer heisst sauber.
# Aufruf: source scripts/lib/email-guard.sh; email_guard_hits <repo-root> <allowlist>
# Allowlist: eine Zeile pro Eintrag, «adresse  # Grund» oder «@domain  # Grund»
#            (Domain-Eintrag deckt auch Subdomains). Ein Eintrag ohne Grund ist ein Treffer.
# Kontext: Test scripts/test-guardrail-emails.sh. Binärdateien überspringt git grep -I.
email_guard_hits() {
  local root="${1:?repo root required}" allow="${2:?allowlist required}"

  # --- Allowlist-Zeilen ohne einzeiligen Grund melden ---
  if [[ -f "$allow" ]]; then
    awk -v f="$allow" '
      /^[[:space:]]*(#|$)/ { next }
      !/[^[:space:]][[:space:]]+#[[:space:]]*[^[:space:]]/ {
        print f ":" FNR ": allowlist entry without a one-line reason"
      }' "$allow"
  fi

  # --- Adressen in getrackten Textdateien (nur Arbeitsbaum, git grep -I = ohne Binär) ---
  # git grep endet mit 1, wenn nichts passt; das ist hier kein Fehler.
  { git -C "$root" grep -I -n -o -E \
    '[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+(\.[A-Za-z0-9-]+)*\.[A-Za-z]{2,}' -- . 2>/dev/null || true; } |
    awk -v allowfile="$allow" '
      BEGIN {
        while ((getline line < allowfile) > 0) {
          sub(/[[:space:]]+#.*$/, "", line)
          gsub(/^[[:space:]]+|[[:space:]]+$/, "", line)
          if (line == "" || line ~ /^#/) continue
          line = tolower(line)
          if (substr(line, 1, 1) == "@") domains[substr(line, 2)] = 1
          else addrs[line] = 1
        }
      }
      function allowed(addr,    dom, d) {
        if (addr in addrs) return 1
        dom = substr(addr, index(addr, "@") + 1)
        if (dom == "users.noreply.github.com") return 1
        if (dom ~ /(^|\.)example\.(com|org|net)$/) return 1
        for (d in domains) {
          if (dom == d) return 1
          if (length(dom) > length(d) && substr(dom, length(dom) - length(d)) == "." d) return 1
        }
        return 0
      }
      {
        # path:line:address — die Adresse ist das letzte Feld.
        addr = $0
        sub(/^.*:/, "", addr)
        if (!allowed(tolower(addr))) print
      }'
}
