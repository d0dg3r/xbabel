#!/usr/bin/env bash
# Zweck: Guardrail «No waiting on the UI side» für Chat-Aktionen (ADR-0038). Gibt jeden
#        direkten Aufruf einer blockierenden Chat-Methode eines **Provider** in einer Datei
#        des HubControllers (crates/xbabel-app/src/controller) oder einer ui_*-Datei aus.
#        Der Hub startet sie über das Aktionspaar und die Hintergrund-Ladung. Erlaubt: Tests
#        (tests/, *_tests/, tests.rs, *_tests.rs) und die Einträge der Allowlist. Leer heisst sauber.
# Aufruf: source scripts/lib/chat-blocking-calls.sh; chat_blocking_call_hits <root> <allowlist>
# Allowlist: eine Zeile pro Pfad oder Verzeichnis (Präfix ab Repo-Wurzel), «pfad  # Grund».
#            Ein Eintrag ohne Grund ist ein Treffer.
# Kontext: Test scripts/test-guardrail-chat-blocking-calls.sh.
CHAT_BLOCKING_METHODS='send_text|mark_read|set_typing|edit_message|soft_delete_message|undo_delete_message|add_reaction|remove_reaction|send_gif|invoke_card_action|send_reply|send_mention|create_scheduled_message|cancel_scheduled_message|open_stream|latest_messages|older_messages'

chat_blocking_call_hits() {
  local root="${1:?root required}" allow="${2:?allowlist required}"

  # --- Allowlist-Zeilen ohne einzeiligen Grund melden ---
  if [[ -f "$allow" ]]; then
    awk -v f="$allow" '
      /^[[:space:]]*(#|$)/ { next }
      !/[^[:space:]][[:space:]]+#[[:space:]]*[^[:space:]]/ {
        print f ":" FNR ": allowlist entry without a one-line reason"
      }' "$allow"
  fi

  [[ -d "$root/crates/xbabel-app/src" ]] || return 0
  # --- Direkte Aufrufe; rg endet mit 1, wenn nichts passt ---
  { (cd "$root" && rg -n --no-heading -g '*.rs' \
    -e "\\.(${CHAT_BLOCKING_METHODS})\\(" crates/xbabel-app/src 2>/dev/null) || true; } |
    awk -v allowfile="$allow" '
      BEGIN {
        while ((getline line < allowfile) > 0) {
          sub(/[[:space:]]+#.*$/, "", line)
          gsub(/^[[:space:]]+|[[:space:]]+$/, "", line)
          if (line == "" || line ~ /^#/) continue
          allowed[++n] = line
        }
      }
      {
        path = substr($0, 1, index($0, ":") - 1)
        if (path !~ /\/controller\// && path !~ /\/ui_[^\/]*\.rs$/ && path !~ /\/ui_[^\/]*\//) next
        if (path ~ /\/tests\// || path ~ /_tests\// || path ~ /(^|\/|_)tests\.rs$/) next
        for (i = 1; i <= n; i++) {
          if (substr(path, 1, length(allowed[i])) == allowed[i]) next
        }
        print
      }'
}
