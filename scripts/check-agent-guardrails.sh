#!/usr/bin/env bash
# Zweck: Mechanische Agent-/Review-Guardrails (Glossary-_Avoid_-IDs, fette Multi-Verhalten-Tests).
# Aufruf: ./scripts/check-agent-guardrails.sh
# Kontext: Ergänzt CODING_STANDARDS.md / GLOSSARY.md; läuft in CI neben dem Qualitätsgate.
# Scope: absichtlich eng — fängt die teams-library-provider-Review-Regressionen, nicht die
# gesamte historische Hub-«open_thread»-Oberfläche (expand–contract separat).
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
# shellcheck source=scripts/lib/teams-engine-name-ban.sh
source "$ROOT/scripts/lib/teams-engine-name-ban.sh"
# shellcheck source=scripts/lib/teams-engine-clone-only.sh
source "$ROOT/scripts/lib/teams-engine-clone-only.sh"
# shellcheck source=scripts/lib/visible-copy.sh
source "$ROOT/scripts/lib/visible-copy.sh"

fail=0

echo "[guardrails] glossary-banned identifiers (core domain + teams library src)"
# Conversation/Channel stand-ins in domain/contracts and library Provider impls.
if rg -n --glob '*.rs' -e '\bthread_id\b' \
  crates/xbabel-core/src \
  >/tmp/xbabel-guard-core.txt 2>/dev/null; then
  echo "Banned thread_id in xbabel-core/src (use conversation_or_channel_id / ConversationId):" >&2
  cat /tmp/xbabel-guard-core.txt >&2
  fail=1
fi

if rg -n --glob '*.rs' -e '\b(with_thread|load_thread)\b|threads:\s*HashMap|\bfn threads\b' \
  crates/xbabel-teams/src \
  >/tmp/xbabel-guard-teams.txt 2>/dev/null; then
  echo "Banned thread* API shape in xbabel-teams/src:" >&2
  cat /tmp/xbabel-guard-teams.txt >&2
  fail=1
fi

echo "[guardrails] InterfaceLanguage catalog copy"
CATALOG="crates/xbabel-app/src/controller/interface_language.rs"
if [[ -f "$CATALOG" ]]; then
  # Glossary: Conversation, not Thread, in catalog sentences.
  if rg -n '"[^"]*Thread[^"]*"' "$CATALOG" >/tmp/xbabel-guard-thread.txt 2>/dev/null; then
    echo "Catalog string says Thread (use Conversation):" >&2
    cat /tmp/xbabel-guard-thread.txt >&2
    fail=1
  fi
  # Glossary: DraftProposal. New settings_*draft* methods name the proposal.
  if rg -n 'fn settings_[a-z0-9_]*draft[a-z0-9_]*' "$CATALOG" \
    | rg -v 'draft_proposal' >/tmp/xbabel-guard-draft.txt 2>/dev/null; then
    echo "Catalog method uses draft without proposal (use DraftProposal):" >&2
    cat /tmp/xbabel-guard-draft.txt >&2
    fail=1
  fi
  # The shell path is the seam. A leaf formatter test does not cover it.
  if rg -q 'fn settings_shown_message' "$CATALOG"; then
    if ! rg -U --multiline-dotall -q '#\[test\][\s\S]{0,1200}settings_shown_message\(' \
      crates/xbabel-app --glob '*.rs'; then
      echo "settings_shown_message has no #[test] that calls it:" >&2
      fail=1
    fi
  fi
fi

echo "[guardrails] Settings UI uses Hub catalog (no discarded InterfaceLanguage, no prose literals)"
# Ignoring InterfaceLanguage while claiming bilingual copy ships English-only chrome.
if rg -n --glob '*.rs' -e 'let _ = language\b' crates/xbabel-app/src >/tmp/xbabel-guard-lang-discard.txt 2>/dev/null; then
  echo "Discarded InterfaceLanguage parameter (use it or drop the param):" >&2
  cat /tmp/xbabel-guard-lang-discard.txt >&2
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
    | sort -u >/tmp/xbabel-guard-ui-literal.txt 2>/dev/null; then
    grep -v -e '^#' -e '^$' "$UI_LITERAL_ALLOW" | sort -u >/tmp/xbabel-guard-ui-literal-allow.txt
    comm -13 /tmp/xbabel-guard-ui-literal-allow.txt /tmp/xbabel-guard-ui-literal.txt >/tmp/xbabel-guard-ui-literal-new.txt || true
    if [[ -s /tmp/xbabel-guard-ui-literal-new.txt ]]; then
      echo "New .child(\"…\") literal in ui_*.rs (route through the Hub catalog, or allowlist a product token):" >&2
      cat /tmp/xbabel-guard-ui-literal-new.txt >&2
      fail=1
    fi
  fi
fi

echo "[guardrails] visible copy (no compound glossary identifier, no raw id)"
# CODING_STANDARDS.md «Visible copy». Known leaks live in the allowlist, which only shrinks.
if ! visible_copy_violations "$ROOT" "$ROOT/scripts/guard-allowlists/visible-copy.txt" \
  >/tmp/xbabel-guard-visible-copy.txt; then
  cat /tmp/xbabel-guard-visible-copy.txt >&2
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
    | sort -u >/tmp/xbabel-guard-clock.txt 2>/dev/null || true
  grep -v -e '^#' -e '^$' "$CLOCK_ALLOW" | sort -u >/tmp/xbabel-guard-clock-allow.txt
  comm -13 /tmp/xbabel-guard-clock-allow.txt /tmp/xbabel-guard-clock.txt >/tmp/xbabel-guard-clock-new.txt || true
  if [[ -s /tmp/xbabel-guard-clock-new.txt ]]; then
    echo "New wall-clock read in crates/xbabel-app/src/controller (take the time from the data, or pass now in as a parameter):" >&2
    cat /tmp/xbabel-guard-clock-new.txt >&2
    fail=1
  fi
fi

echo "[guardrails] casual thread in specs and ADRs"
# Glossary: Conversation / Channel. Protocol tokens and the frozen line list stay.
DOCS_THREAD_ALLOW="$ROOT/scripts/guard-allowlists/docs-thread.txt"
if rg -n -i -e '\bthreads?\b' docs/specs docs/adr \
  | rg -v -e 'threadType' -e 'productThreadType' -e 'threaded' -e 'threading' -e 'get_thread_messages' -e 'thread id' \
  | sed -E 's/^([^:]+):[0-9]+:/\1:/' \
  | sort -u >/tmp/xbabel-guard-docs-thread.txt 2>/dev/null; then
  if [[ ! -f "$DOCS_THREAD_ALLOW" ]]; then
    echo "Missing $DOCS_THREAD_ALLOW" >&2
    fail=1
  else
    comm -13 <(sort -u "$DOCS_THREAD_ALLOW") /tmp/xbabel-guard-docs-thread.txt >/tmp/xbabel-guard-docs-thread-new.txt || true
    if [[ -s /tmp/xbabel-guard-docs-thread-new.txt ]]; then
      echo "Casual «thread» in docs/specs or docs/adr (use Conversation or Channel):" >&2
      cat /tmp/xbabel-guard-docs-thread-new.txt >&2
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
  if rg -n --glob '*.rs' -e "$pat" crates >/tmp/xbabel-guard-fat.txt 2>/dev/null; then
    echo "Fat multi-behavior test matched /$pat/:" >&2
    cat /tmp/xbabel-guard-fat.txt >&2
    fail=1
  fi
done

echo "[guardrails] banned upstream Teams project name (ADR-0021 allowlist)"
teams_engine_name_ban_hits "$ROOT" >/tmp/xbabel-guard-teams-name.txt
if [[ -s /tmp/xbabel-guard-teams-name.txt ]]; then
  echo "Banned upstream Teams project name strings outside ADR-0021 allowlist:" >&2
  cat /tmp/xbabel-guard-teams-name.txt >&2
  fail=1
fi

echo "[guardrails] clone-only Teams Engine (no sibling checkout instructions)"
teams_engine_clone_only_hits "$ROOT" >/tmp/xbabel-guard-clone-only.txt
if [[ -s /tmp/xbabel-guard-clone-only.txt ]]; then
  echo "Living docs or Hub Cargo.toml still require a sibling Teams library checkout:" >&2
  cat /tmp/xbabel-guard-clone-only.txt >&2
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
    >/tmp/xbabel-guard-dead-code.txt || true
  if [[ -s /tmp/xbabel-guard-dead-code.txt ]]; then
    echo "New allow(dead_code) in crates/xbabel-app/src/controller (call it from ui_*.rs or main.rs):" >&2
    cat /tmp/xbabel-guard-dead-code.txt >&2
    fail=1
  fi
fi

echo "[guardrails] spec still says tickets are not cut"
: >/tmp/xbabel-guard-uncut.txt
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
    echo "${slug}: spec still says tickets are not cut" >>/tmp/xbabel-guard-uncut.txt
  fi
done
if [[ -s /tmp/xbabel-guard-uncut.txt ]]; then
  echo "Spec still says tickets are not cut after issues/ exists:" >&2
  cat /tmp/xbabel-guard-uncut.txt >&2
  fail=1
fi

echo "[guardrails] spec ready-for-agent with every ticket done"
# Frontier map: a finished ticket graph must close the spec Status (docs/agents/issue-tracker.md).
# ticket/* branches inherit that graph before step 9; the close lands on feat/<slug>.
: >/tmp/xbabel-guard-stale-spec.txt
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
    echo "${slug}: spec is ready-for-agent but every issues/*.md is done" >>/tmp/xbabel-guard-stale-spec.txt
  fi
done
if [[ -s /tmp/xbabel-guard-stale-spec.txt ]]; then
  echo "Spec still ready-for-agent after every ticket is done (set Status: done + drop README marker):" >&2
  cat /tmp/xbabel-guard-stale-spec.txt >&2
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
  : >/tmp/xbabel-guard-ceilings-seen.txt
  find crates -name '*.rs' -not -path '*/target/*' | sort >/tmp/xbabel-guard-rs-files.txt
  while IFS= read -r file; do
    lines=$(wc -l <"$file" | tr -d ' ')
    recorded=$(awk -v p="$file" '$1 == p { print $2; exit }' "$CEILING_FILE")
    if [[ -n "$recorded" ]]; then
      printf '%s\n' "$file" >>/tmp/xbabel-guard-ceilings-seen.txt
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
  done </tmp/xbabel-guard-rs-files.txt
  awk '$1 !~ /^#/ && NF >= 2 { print $1 }' "$CEILING_FILE" | sort >/tmp/xbabel-guard-ceilings-listed.txt
  while IFS= read -r listed; do
    [[ -n "$listed" ]] || continue
    if ! grep -qx "$listed" /tmp/xbabel-guard-ceilings-seen.txt; then
      echo "Ceiling row has no source file: $listed" >&2
      fail=1
    fi
  done </tmp/xbabel-guard-ceilings-listed.txt
  if git cat-file -e HEAD:"scripts/guard-allowlists/rust-file-ceilings.txt" 2>/dev/null; then
    git show HEAD:scripts/guard-allowlists/rust-file-ceilings.txt >/tmp/xbabel-guard-ceilings-head.txt
    awk '$1 !~ /^#/ && NF >= 2 { print $1, $2 }' "$CEILING_FILE" >/tmp/xbabel-guard-ceilings-now.txt
    while read -r path now; do
      [[ -n "$path" ]] || continue
      old=$(awk -v p="$path" '$1 == p { print $2; exit }' /tmp/xbabel-guard-ceilings-head.txt)
      if [[ -n "$old" && "$now" -gt "$old" ]]; then
        echo "Ceiling for $path rose from $old to $now. Ceilings only shrink." >&2
        fail=1
      fi
    done </tmp/xbabel-guard-ceilings-now.txt
  fi
fi

echo "[guardrails] docs/FEATURES.md covers every spec in docs/specs/README.md"
: >/tmp/xbabel-guard-features-missing.txt
if [[ "$branch" == ticket/* ]]; then
  echo "[guardrails] features-index check waits for the integration branch"
elif [[ ! -f "docs/FEATURES.md" ]]; then
  echo "Missing docs/FEATURES.md" >&2
  fail=1
else
  while IFS= read -r slug; do
    [[ -n "$slug" ]] || continue
    if ! rg -q "specs/${slug}/spec\.md" docs/FEATURES.md; then
      echo "${slug}: listed in docs/specs/README.md but missing from docs/FEATURES.md" >>/tmp/xbabel-guard-features-missing.txt
    fi
  done < <(rg -o '\(([a-z0-9-]+)/spec\.md\)' -r '$1' docs/specs/README.md | sort -u)
  if [[ -s /tmp/xbabel-guard-features-missing.txt ]]; then
    echo "Spec slug missing from docs/FEATURES.md (update docs/FEATURES.md on spec close):" >&2
    cat /tmp/xbabel-guard-features-missing.txt >&2
    fail=1
  fi
fi

if [[ "$fail" -ne 0 ]]; then
  echo "[guardrails] FAIL" >&2
  exit 1
fi

echo "[guardrails] OK"
