#!/usr/bin/env bash
# Zweck: Mechanische Agent-/Review-Guardrails (Glossary-_Avoid_-IDs, fette Multi-Verhalten-Tests,
#        E-Mail-Adressen nur auf erfundenen Domains).
# Aufruf: ./scripts/check-agent-guardrails.sh
# Kontext: Ergänzt CODING_STANDARDS.md / GLOSSARY.md; läuft in CI neben dem Qualitätsgate.
# Scope: absichtlich eng — fängt die teams-library-provider-Review-Regressionen, nicht die
# gesamte historische Hub-«open_thread»-Oberfläche (expand–contract separat).
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

# Fast jede Prüfung ruft rg. Fehlt es, liefert «if rg …» nur «kein Treffer», und die
# Prüfungen gingen still durch. Darum hier hart abbrechen.
if ! command -v rg >/dev/null 2>&1; then
  echo "[guardrails] FAIL: rg (ripgrep) fehlt; installieren (apt/pacman: ripgrep)" >&2
  exit 1
fi

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
# shellcheck source=scripts/lib/teams-engine-name-ban.sh
source "$ROOT/scripts/lib/teams-engine-name-ban.sh"
# shellcheck source=scripts/lib/teams-engine-clone-only.sh
source "$ROOT/scripts/lib/teams-engine-clone-only.sh"
# shellcheck source=scripts/lib/visible-copy.sh
source "$ROOT/scripts/lib/visible-copy.sh"
# shellcheck source=scripts/lib/catalog-copy.sh
source "$ROOT/scripts/lib/catalog-copy.sh"
# shellcheck source=scripts/lib/dev-fixtures-off.sh
source "$ROOT/scripts/lib/dev-fixtures-off.sh"
# shellcheck source=scripts/lib/email-guard.sh
source "$ROOT/scripts/lib/email-guard.sh"
# shellcheck source=scripts/lib/chat-blocking-calls.sh
source "$ROOT/scripts/lib/chat-blocking-calls.sh"
# shellcheck source=scripts/lib/public-readme.sh
source "$ROOT/scripts/lib/public-readme.sh"

# Eigenes Temp-Verzeichnis pro Lauf: parallele Läufe (zwei Worktrees) teilen keine Dateien.
GUARD_TMP="$(mktemp -d "${TMPDIR:-/tmp}/xbabel-guard.XXXXXX")"
trap 'rm -rf "$GUARD_TMP"' EXIT

fail=0

echo "[guardrails] glossary-banned identifiers (core domain + teams library src)"
# Conversation/Channel stand-ins in domain/contracts and library Provider impls.
if rg -n --glob '*.rs' -e '\bthread_id\b' \
  crates/xbabel-core/src \
  >"$GUARD_TMP"/core.txt 2>/dev/null; then
  echo "Banned thread_id in xbabel-core/src (use conversation_or_channel_id / ConversationId):" >&2
  cat "$GUARD_TMP"/core.txt >&2
  fail=1
fi

if rg -n --glob '*.rs' -e '\b(with_thread|load_thread)\b|threads:\s*HashMap|\bfn threads\b' \
  crates/xbabel-teams/src \
  >"$GUARD_TMP"/teams.txt 2>/dev/null; then
  echo "Banned thread* API shape in xbabel-teams/src:" >&2
  cat "$GUARD_TMP"/teams.txt >&2
  fail=1
fi

echo "[guardrails] InterfaceLanguage catalog copy"
CATALOG="crates/xbabel-app/src/controller/interface_language"
# The catalog is a directory of copy_*.rs children; scripts/lib/catalog-copy.sh scans all of it.
if ! catalog_copy_violations "$CATALOG" >"$GUARD_TMP"/catalog-copy.txt; then
  cat "$GUARD_TMP"/catalog-copy.txt >&2
  fail=1
fi
# The shell path is the seam. A leaf formatter test does not cover it.
if rg -q 'fn settings_shown_message' "$CATALOG"; then
  if ! rg -U --multiline-dotall -q '#\[test\][\s\S]{0,1200}settings_shown_message\(' \
    crates/xbabel-app --glob '*.rs'; then
    echo "settings_shown_message has no #[test] that calls it:" >&2
    fail=1
  fi
else
  echo "settings_shown_message is missing from $CATALOG" >&2
  fail=1
fi

echo "[guardrails] Settings UI uses Hub catalog (no discarded InterfaceLanguage, no prose literals)"
# Ignoring InterfaceLanguage while claiming bilingual copy ships English-only chrome.
if rg -n --glob '*.rs' -e 'let _ = language\b' crates/xbabel-app/src >"$GUARD_TMP"/lang-discard.txt 2>/dev/null; then
  echo "Discarded InterfaceLanguage parameter (use it or drop the param):" >&2
  cat "$GUARD_TMP"/lang-discard.txt >&2
  fail=1
fi
# Any .child("…") literal in a shell file is catalog copy. Known product tokens live in the allowlist.
UI_LITERAL_ALLOW="$ROOT/scripts/guard-allowlists/ui-child-literals.txt"
if [[ ! -f "$UI_LITERAL_ALLOW" ]]; then
  echo "Missing $UI_LITERAL_ALLOW" >&2
  fail=1
else
  if rg -n --glob 'ui_*.rs' --glob 'ui_*/*.rs' --glob 'ui_*/*/*.rs' '\.child\("[^"]+"\)' crates/xbabel-app/src \
    | sed -E 's/^([^:]+):[0-9]+:/\1:/' \
    | sort -u >"$GUARD_TMP"/ui-literal.txt 2>/dev/null; then
    grep -v -e '^#' -e '^$' "$UI_LITERAL_ALLOW" | sort -u >"$GUARD_TMP"/ui-literal-allow.txt
    comm -13 "$GUARD_TMP"/ui-literal-allow.txt "$GUARD_TMP"/ui-literal.txt >"$GUARD_TMP"/ui-literal-new.txt || true
    if [[ -s "$GUARD_TMP"/ui-literal-new.txt ]]; then
      echo "New .child(\"…\") literal in ui_*.rs (route through the Hub catalog, or allowlist a product token):" >&2
      cat "$GUARD_TMP"/ui-literal-new.txt >&2
      fail=1
    fi
  fi
fi

echo "[guardrails] every click of the shell has a role and a name"
# docs/specs/screen-readers: a click on an element without a role does not exist for a screen reader.
source "$ROOT/scripts/lib/nameless-clicks.sh"
nameless_clicks "$ROOT" >"$GUARD_TMP"/nameless.txt || fail=1
if [[ -s "$GUARD_TMP"/nameless.txt ]]; then
  echo "Click without a role and a name (build the control with .spoken(id, role, name), or say why it is none: // no-role: …):" >&2
  cat "$GUARD_TMP"/nameless.txt >&2
  fail=1
fi

echo "[guardrails] visible copy (no compound glossary identifier, no raw id)"
# CODING_STANDARDS.md «Visible copy». No exception list: every hit fails.
if ! visible_copy_violations "$ROOT" >"$GUARD_TMP"/visible-copy.txt; then
  cat "$GUARD_TMP"/visible-copy.txt >&2
  fail=1
fi

echo "[guardrails] new wall-clock read in the Hub controller"
# A list rule that reads the wall clock depends on the day a test runs. Frozen reads live in the allowlist.
CLOCK_ALLOW="$ROOT/scripts/guard-allowlists/controller-wall-clock.txt"
if [[ ! -f "$CLOCK_ALLOW" ]]; then
  echo "Missing $CLOCK_ALLOW" >&2
  fail=1
else
  rg -n '(Utc|Local)::now\(\)|SystemTime::now\(\)' crates/xbabel-app/src/controller \
    | sed -E 's/^([^:]+):[0-9]+:/\1:/' \
    | sort -u >"$GUARD_TMP"/clock.txt 2>/dev/null || true
  grep -v -e '^#' -e '^$' "$CLOCK_ALLOW" | sort -u >"$GUARD_TMP"/clock-allow.txt
  comm -13 "$GUARD_TMP"/clock-allow.txt "$GUARD_TMP"/clock.txt >"$GUARD_TMP"/clock-new.txt || true
  if [[ -s "$GUARD_TMP"/clock-new.txt ]]; then
    echo "New wall-clock read in crates/xbabel-app/src/controller (take the time from the data, or pass now in as a parameter):" >&2
    cat "$GUARD_TMP"/clock-new.txt >&2
    fail=1
  fi
fi

echo "[guardrails] blocking chat call in the Hub controller or a ui_*.rs file"
# CODING_STANDARDS.md «No waiting on the UI side», ADR-0038. The wrapper lives in the allowlist.
CHAT_CALLS_ALLOW="$ROOT/scripts/guard-allowlists/chat-blocking-calls.txt"
if [[ ! -f "$CHAT_CALLS_ALLOW" ]]; then
  echo "Missing $CHAT_CALLS_ALLOW" >&2
  fail=1
else
  chat_blocking_call_hits "$ROOT" "$CHAT_CALLS_ALLOW" >"$GUARD_TMP"/chat-calls.txt
  if [[ -s "$GUARD_TMP"/chat-calls.txt ]]; then
    echo "Blocking chat call of a Provider on the UI side (start it through the chat action pair or the background load):" >&2
    cat "$GUARD_TMP"/chat-calls.txt >&2
    fail=1
  fi
fi

echo "[guardrails] German Provider text in the Hub controller"
# A ProviderError the Hub controller builds is shown as is; its text comes from the catalog
# in the InterfaceLanguage (claims-match-code 03). Today's German lines are frozen.
GERMAN_ALLOW="$ROOT/scripts/guard-allowlists/german-provider-errors.txt"
if [[ ! -f "$GERMAN_ALLOW" ]]; then
  echo "Missing $GERMAN_ALLOW" >&2
  fail=1
else
  rg -n -U --pcre2 \
    'ProviderError::new\(\s*"[^"]*([äöüÄÖÜß]|\b(Kein|Keine|nicht|für|fehlgeschlagen|Konto|unbekannt|Unbekannt)\b)' \
    crates/xbabel-app/src/controller \
    -g '!**/tests/**' -g '!**/*tests.rs' -g '!**/tests.rs' -g '!**/*_tests/**' \
    | sed -E 's/^([^:]+):[0-9]+:/\1:/' \
    | sort -u >"$GUARD_TMP"/german.txt 2>/dev/null || true
  grep -v -e '^#' -e '^$' "$GERMAN_ALLOW" | sort -u >"$GUARD_TMP"/german-allow.txt
  comm -13 "$GUARD_TMP"/german-allow.txt "$GUARD_TMP"/german.txt >"$GUARD_TMP"/german-new.txt || true
  if [[ -s "$GUARD_TMP"/german-new.txt ]]; then
    echo "New German ProviderError text in crates/xbabel-app/src/controller (take it from the catalog):" >&2
    cat "$GUARD_TMP"/german-new.txt >&2
    fail=1
  fi
fi

echo "[guardrails] dropped write in the Hub controller and views"
# A failed write must reach a DiagnosticEvent and a status line (hub-store-resilience).
WRITES_ALLOW="$ROOT/scripts/guard-allowlists/dropped-writes.txt"
if [[ ! -f "$WRITES_ALLOW" ]]; then
  echo "Missing $WRITES_ALLOW" >&2
  fail=1
else
  rg -n -U --pcre2 \
    'let _ = (self\s*\.\s*store\b|(this|self)\.hub\s*\.\s*(set_[a-z_]+|persist_config|save_[a-z_]+|confirm_[a-z_]+|remove_[a-z_]+|store\b))' \
    crates/xbabel-app/src/controller crates/xbabel-app/src/ui_*.rs crates/xbabel-app/src/ui_* \
    crates/xbabel-app/src/main.rs \
    -g '!**/tests/**' -g '!**/*tests.rs' -g '!**/tests.rs' \
    | sed -E 's/^([^:]+):[0-9]+:/\1:/' \
    | sort -u >"$GUARD_TMP"/writes.txt 2>/dev/null || true
  grep -v -e '^#' -e '^$' "$WRITES_ALLOW" | sort -u >"$GUARD_TMP"/writes-allow.txt
  comm -13 "$GUARD_TMP"/writes-allow.txt "$GUARD_TMP"/writes.txt >"$GUARD_TMP"/writes-new.txt || true
  if [[ -s "$GUARD_TMP"/writes-new.txt ]]; then
    echo "Dropped write result (use note_store_write in the controller, show_write in views):" >&2
    cat "$GUARD_TMP"/writes-new.txt >&2
    fail=1
  fi
fi

echo "[guardrails] casual thread in specs and ADRs"
# Glossary: Conversation / Channel. Protocol tokens and the frozen line list stay.
DOCS_THREAD_ALLOW="$ROOT/scripts/guard-allowlists/docs-thread.txt"
if rg -n -i -e '\bthreads?\b' docs/specs docs/adr \
  | rg -v -e 'threadType' -e 'productThreadType' -e 'threaded' -e 'threading' -e 'get_thread_messages' -e 'thread id' \
  | sed -E 's/^([^:]+):[0-9]+:/\1:/' \
  | sort -u >"$GUARD_TMP"/docs-thread.txt 2>/dev/null; then
  if [[ ! -f "$DOCS_THREAD_ALLOW" ]]; then
    echo "Missing $DOCS_THREAD_ALLOW" >&2
    fail=1
  else
    comm -13 <(sort -u "$DOCS_THREAD_ALLOW") "$GUARD_TMP"/docs-thread.txt >"$GUARD_TMP"/docs-thread-new.txt || true
    if [[ -s "$GUARD_TMP"/docs-thread-new.txt ]]; then
      echo "Casual «thread» in docs/specs or docs/adr (use Conversation or Channel):" >&2
      cat "$GUARD_TMP"/docs-thread-new.txt >&2
      fail=1
    fi
  fi
fi

echo "[guardrails] fat multi-behavior test names (TDD hard-stop patterns)"
# Patterns called out in .agents/skills/tdd/SKILL.md and the library-provider review.
FAT_PATTERNS=(
  'fn\s+answers_mutes_and_hangs'
  'fn\s+places_.*_and_mutes_and_hangs'
  'fn\s+edit_delete_typing_and_receipts'
  'fn\s+soft_delete_and_undo_on_'
  'fn\s+adds_reaction_and_gif_on_'
  'fn\s+personal_channel_and_call_fail'
  'fn\s+personal_edit_delete_typing_receipts'
  'fn\s+org_library_chat_refresh_caches_boot_filters_by_context_and_keeps'
)

for pat in "${FAT_PATTERNS[@]}"; do
  if rg -n --glob '*.rs' -e "$pat" crates >"$GUARD_TMP"/fat.txt 2>/dev/null; then
    echo "Fat multi-behavior test matched /$pat/:" >&2
    cat "$GUARD_TMP"/fat.txt >&2
    fail=1
  fi
done

echo "[guardrails] banned upstream Teams project name (ADR-0021 allowlist)"
teams_engine_name_ban_hits "$ROOT" >"$GUARD_TMP"/teams-name.txt
if [[ -s "$GUARD_TMP"/teams-name.txt ]]; then
  echo "Banned upstream Teams project name strings outside ADR-0021 allowlist:" >&2
  cat "$GUARD_TMP"/teams-name.txt >&2
  fail=1
fi

echo "[guardrails] dev fixtures stay out of release builds"
# The screenshot-fixtures feature shows made-up messages; PKGBUILD, release workflow and the
# app crate's default features never turn it on (docs/specs/readme-screenshots/spec.md).
dev_fixtures_release_hits "$ROOT" >"$GUARD_TMP"/dev-fixtures.txt
if [[ -s "$GUARD_TMP"/dev-fixtures.txt ]]; then
  echo "A release build or the default build turns on the dev fixtures (screenshot-fixtures):" >&2
  cat "$GUARD_TMP"/dev-fixtures.txt >&2
  fail=1
fi

echo "[guardrails] e-mail addresses only on made-up domains (ADR-0037)"
# example.com/.org/.net, GitHub-Noreply und die Allowlist; vendor/ zählt mit, Binärdateien nicht.
EMAIL_ALLOW="$ROOT/scripts/guard-allowlists/emails.txt"
if [[ ! -f "$EMAIL_ALLOW" ]]; then
  echo "Missing $EMAIL_ALLOW" >&2
  fail=1
else
  email_guard_hits "$ROOT" "$EMAIL_ALLOW" >"$GUARD_TMP"/emails.txt
  if [[ -s "$GUARD_TMP"/emails.txt ]]; then
    echo "E-mail address on a real domain (use example.com, or allowlist it with a reason in $EMAIL_ALLOW):" >&2
    cat "$GUARD_TMP"/emails.txt >&2
    fail=1
  fi
fi

echo "[guardrails] clone-only Teams Engine (no sibling checkout instructions)"
teams_engine_clone_only_hits "$ROOT" >"$GUARD_TMP"/clone-only.txt
if [[ -s "$GUARD_TMP"/clone-only.txt ]]; then
  echo "Living docs or Hub Cargo.toml still require a sibling Teams library checkout:" >&2
  cat "$GUARD_TMP"/clone-only.txt >&2
  fail=1
fi

echo "[guardrails] no DevTools port in production code (docs/specs/cdp-pipe/spec.md)"
# Chromium talks to the Hub over --remote-debugging-pipe only; a DevTools port would let any
# local process drive the signed-in Teams page (audit B1).
rg -n --glob 'crates/*/src/**/*.rs' -e '--remote-debugging-port' -e 'pick_free_port' crates \
  >"$GUARD_TMP"/devtools-port.txt || true
if [[ -s "$GUARD_TMP"/devtools-port.txt ]]; then
  echo "A DevTools port in production code (use the DevTools pipe, xbabel_core::cdp_pipe):" >&2
  cat "$GUARD_TMP"/devtools-port.txt >&2
  fail=1
fi

echo "[guardrails] new allow(dead_code) on the Hub controller"
# A controller method the shell never calls stays green under clippy once this attribute is added.
if git rev-parse --verify -q main >/dev/null 2>&1; then
  dead_base="$(git merge-base HEAD main 2>/dev/null || true)"
elif git rev-parse --verify -q origin/main >/dev/null 2>&1; then
  dead_base="$(git merge-base HEAD origin/main 2>/dev/null || true)"
else
  dead_base=""
fi
if [[ -n "${dead_base}" && "${dead_base}" != "$(git rev-parse HEAD)" ]]; then
  git diff -U0 "${dead_base}" -- crates/xbabel-app/src/controller \
    | awk '/^\+\+\+ /{next} /^\+[^+]/ && /allow\(dead_code\)/' \
    >"$GUARD_TMP"/dead-code.txt || true
  if [[ -s "$GUARD_TMP"/dead-code.txt ]]; then
    echo "New allow(dead_code) in crates/xbabel-app/src/controller (call it from ui_*.rs or main.rs):" >&2
    cat "$GUARD_TMP"/dead-code.txt >&2
    fail=1
  fi
fi

echo "[guardrails] spec still says tickets are not cut"
: >"$GUARD_TMP"/uncut.txt
for spec in docs/specs/*/spec.md; do
  [[ -f "$spec" ]] || continue
  slug="$(basename "$(dirname "$spec")")"
  issues_dir="docs/specs/${slug}/issues"
  [[ -d "$issues_dir" ]] || continue
  shopt -s nullglob
  issue_files=("$issues_dir"/*.md)
  shopt -u nullglob
  [[ ${#issue_files[@]} -gt 0 ]] || continue
  if rg -q 'Tickets are not cut yet' "$spec"; then
    echo "${slug}: spec still says tickets are not cut" >>"$GUARD_TMP"/uncut.txt
  fi
done
if [[ -s "$GUARD_TMP"/uncut.txt ]]; then
  echo "Spec still says tickets are not cut after issues/ exists:" >&2
  cat "$GUARD_TMP"/uncut.txt >&2
  fail=1
fi

echo "[guardrails] spec ready-for-agent with every ticket done"
# Frontier map: a finished ticket graph must close the spec Status (docs/agents/issue-tracker.md).
# ticket/* branches inherit that graph before step 9; the close lands on feat/<slug>.
: >"$GUARD_TMP"/stale-spec.txt
branch="$(git rev-parse --abbrev-ref HEAD 2>/dev/null || true)"
if [[ "$branch" == ticket/* ]]; then
  echo "[guardrails] stale-spec check waits for the integration branch"
else
for spec in docs/specs/*/spec.md; do
  [[ -f "$spec" ]] || continue
  slug="$(basename "$(dirname "$spec")")"
  issues_dir="docs/specs/${slug}/issues"
  [[ -d "$issues_dir" ]] || continue
  shopt -s nullglob
  issue_files=("$issues_dir"/*.md)
  shopt -u nullglob
  [[ ${#issue_files[@]} -gt 0 ]] || continue
  if ! rg -q '^\*\*Status:\*\*.*ready-for-agent' "$spec"; then
    continue
  fi
  all_done=1
  for issue in "${issue_files[@]}"; do
    if ! rg -q '^\*\*Status:\*\*[[:space:]]*done\b' "$issue"; then
      all_done=0
      break
    fi
  done
  if [[ "$all_done" -eq 1 ]]; then
    echo "${slug}: spec is ready-for-agent but every issues/*.md is done" >>"$GUARD_TMP"/stale-spec.txt
  fi
done
if [[ -s "$GUARD_TMP"/stale-spec.txt ]]; then
  echo "Spec still ready-for-agent after every ticket is done (set Status: done + drop README marker):" >&2
  cat "$GUARD_TMP"/stale-spec.txt >&2
  fail=1
fi
fi

echo "[guardrails] rust file ceilings (1200 lines; frozen files only shrink)"
# Gesetz: docs/agents/file-shape.md. Zeilenzahl ist wc -l. vendor/ zählt nicht.
CEILING_FILE="$ROOT/scripts/guard-allowlists/rust-file-ceilings.txt"
LIMIT=1200
if [[ ! -f "$CEILING_FILE" ]]; then
  echo "Missing $CEILING_FILE" >&2
  fail=1
else
  : >"$GUARD_TMP"/ceilings-seen.txt
  find crates -name '*.rs' -not -path '*/target/*' | sort >"$GUARD_TMP"/rs-files.txt
  while IFS= read -r file; do
    lines=$(wc -l <"$file" | tr -d ' ')
    recorded=$(awk -v p="$file" '$1 == p { print $2; exit }' "$CEILING_FILE")
    if [[ -n "$recorded" ]]; then
      printf '%s\n' "$file" >>"$GUARD_TMP"/ceilings-seen.txt
      if (( lines <= LIMIT )); then
        echo "$file has $lines lines. Remove its ceiling row (limit is $LIMIT)." >&2
        fail=1
      elif (( lines != recorded )); then
        echo "$file has $lines lines; ceiling is $recorded. Move the new behaviour into the sibling from docs/agents/code-matrix.md, then set the row to the new wc -l. Raising the file is refused." >&2
        fail=1
      fi
    elif (( lines > LIMIT )); then
      if [[ "$file" == "crates/xbabel-core/src/domain.rs" ]]; then
        continue
      fi
      echo "$file has $lines lines and no ceiling row. Put the behaviour in a sibling under 1200 lines (docs/agents/code-matrix.md)." >&2
      fail=1
    fi
  done <"$GUARD_TMP"/rs-files.txt
  awk '$1 !~ /^#/ && NF >= 2 { print $1 }' "$CEILING_FILE" | sort >"$GUARD_TMP"/ceilings-listed.txt
  while IFS= read -r listed; do
    [[ -n "$listed" ]] || continue
    if ! grep -qx "$listed" "$GUARD_TMP"/ceilings-seen.txt; then
      echo "Ceiling row has no source file: $listed" >&2
      fail=1
    fi
  done <"$GUARD_TMP"/ceilings-listed.txt
  if git cat-file -e HEAD:"scripts/guard-allowlists/rust-file-ceilings.txt" 2>/dev/null; then
    git show HEAD:scripts/guard-allowlists/rust-file-ceilings.txt >"$GUARD_TMP"/ceilings-head.txt
    awk '$1 !~ /^#/ && NF >= 2 { print $1, $2 }' "$CEILING_FILE" >"$GUARD_TMP"/ceilings-now.txt
    while read -r path now; do
      [[ -n "$path" ]] || continue
      old=$(awk -v p="$path" '$1 == p { print $2; exit }' "$GUARD_TMP"/ceilings-head.txt)
      if [[ -n "$old" && "$now" -gt "$old" ]]; then
        echo "Ceiling for $path rose from $old to $now. Ceilings only shrink." >&2
        fail=1
      fi
    done <"$GUARD_TMP"/ceilings-now.txt
  fi
fi

echo "[guardrails] public README keeps the locked pitch, no brand ban, contribute, no Windows"
if ! public_readme_violations "$ROOT"; then
  fail=1
fi

echo "[guardrails] glossary Hub/Today/mail entries keep unshipped mail as planned"
if ! public_readme_glossary_hub_mail "$ROOT"; then
  fail=1
fi
if ! public_readme_glossary_today_mail "$ROOT"; then
  fail=1
fi
if ! public_readme_glossary_mailsource_mail "$ROOT"; then
  fail=1
fi
if ! public_readme_glossary_mailmessage_mail "$ROOT"; then
  fail=1
fi

echo "[guardrails] relative links in README, CONTRIBUTING, and the code of conduct resolve"
if ! public_readme_relative_links "$ROOT"; then
  fail=1
fi

echo "[guardrails] docs/FEATURES.md covers every spec in docs/specs/README.md"
: >"$GUARD_TMP"/features-missing.txt
if [[ "$branch" == ticket/* ]]; then
  echo "[guardrails] features-index check waits for the integration branch"
elif [[ ! -f "docs/FEATURES.md" ]]; then
  echo "Missing docs/FEATURES.md" >&2
  fail=1
else
  while IFS= read -r slug; do
    [[ -n "$slug" ]] || continue
    if ! rg -q "specs/${slug}/spec\.md" docs/FEATURES.md; then
      echo "${slug}: listed in docs/specs/README.md but missing from docs/FEATURES.md" >>"$GUARD_TMP"/features-missing.txt
    fi
  done < <(rg -o '\(([a-z0-9-]+)/spec\.md\)' -r '$1' docs/specs/README.md | sort -u)
  if [[ -s "$GUARD_TMP"/features-missing.txt ]]; then
    echo "Spec slug missing from docs/FEATURES.md (update docs/FEATURES.md on spec close):" >&2
    cat "$GUARD_TMP"/features-missing.txt >&2
    fail=1
  fi
fi

if [[ "$fail" -ne 0 ]]; then
  echo "[guardrails] FAIL" >&2
  exit 1
fi

echo "[guardrails] OK"
