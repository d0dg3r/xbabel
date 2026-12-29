#!/usr/bin/env bash
# Zweck: Inventar der Upstream-Bibliothek gegen Fixture-Repos, ohne Netz.
# Aufruf: ./scripts/test-upstream-inventory.sh
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
INVENTORY="$ROOT/scripts/upstream-inventory.sh"

fail() {
  echo "[test-upstream-inventory] FAIL: $*" >&2
  exit 1
}

make_repo() {
  local dir="$1"
  mkdir -p "$dir"
  git -C "$dir" init -q -b main
  git -C "$dir" config user.email "sync@example.com"
  git -C "$dir" config user.name "Sync Fixture"
}

commit_file() {
  local dir="$1" path="$2" subject="$3"
  mkdir -p "$dir/$(dirname "$path")"
  printf '%s\n' "$subject" >"$dir/$path"
  git -C "$dir" add "$path"
  git -C "$dir" commit -q -m "$subject"
}

# --- ticket 01: a commit after the cursor is listed with SHA, subject, path ---
tmpdir="$(mktemp -d)"
trap 'rm -rf "$tmpdir"' EXIT

repo="$tmpdir/upstream"
make_repo "$repo"
commit_file "$repo" "README.md" "base"
cursor="$(git -C "$repo" rev-parse HEAD)"
commit_file "$repo" "crates/calling/src/lib.rs" "fix(calls): recover after ICE failure"
wanted="$(git -C "$repo" rev-parse HEAD)"

if [[ ! -x "$INVENTORY" ]]; then
  fail "inventory command is missing: $INVENTORY"
fi

out="$("$INVENTORY" --repo "$repo" --cursor "$cursor")"
grep -q "$wanted" <<<"$out" || fail "stdout missing SHA $wanted: $out"
grep -q "fix(calls): recover after ICE failure" <<<"$out" || fail "stdout missing subject: $out"
grep -q "crates/calling/src/lib.rs" <<<"$out" || fail "stdout missing path: $out"

# --- ticket 01: the cursor commit itself is absent ---
grep -q "$cursor" <<<"$out" && fail "stdout listed the cursor SHA $cursor: $out"

# --- ticket 01: a merge commit after the cursor is absent ---
merge_repo="$tmpdir/merge"
make_repo "$merge_repo"
commit_file "$merge_repo" "README.md" "base"
merge_cursor="$(git -C "$merge_repo" rev-parse HEAD)"
git -C "$merge_repo" checkout -q -b side
commit_file "$merge_repo" "side.txt" "side work"
git -C "$merge_repo" checkout -q main
commit_file "$merge_repo" "main.txt" "main work"
git -C "$merge_repo" merge -q --no-ff -m "merge side into main" side
merge_sha="$(git -C "$merge_repo" rev-parse HEAD)"
merge_out="$("$INVENTORY" --repo "$merge_repo" --cursor "$merge_cursor")"
grep -q "$merge_sha" <<<"$merge_out" && fail "stdout listed merge SHA $merge_sha: $merge_out"
grep -q "main work" <<<"$merge_out" || fail "stdout missing the non-merge commit: $merge_out"

# --- ticket 01: a missing upstream tip exits non-zero ---
empty="$tmpdir/empty"
mkdir -p "$empty"
set +e
"$INVENTORY" --repo "$empty" --cursor "$cursor" >/dev/null 2>"$tmpdir/empty.err"
empty_status=$?
set -e
if [[ "$empty_status" -eq 0 ]]; then
  fail "inventory succeeded on a directory that is not an upstream repo"
fi

# --- ticket 02: a commit that touches crates/calling is marked vendored ---
vendored_line="$(grep "$wanted" <<<"$out" || true)"
grep -q $'\tvendored\t' <<<"$vendored_line" || fail "calling commit is not marked vendored: $vendored_line"

# --- ticket 02: an application-shell path is not vendored ---
shell_repo="$tmpdir/shell"
make_repo "$shell_repo"
commit_file "$shell_repo" "README.md" "base"
shell_cursor="$(git -C "$shell_repo" rev-parse HEAD)"
commit_file "$shell_repo" "crates/app/src/main.rs" "feat(theme): follow the desktop theme"
shell_sha="$(git -C "$shell_repo" rev-parse HEAD)"
shell_out="$("$INVENTORY" --repo "$shell_repo" --cursor "$shell_cursor")"
shell_line="$(grep "$shell_sha" <<<"$shell_out" || true)"
[[ -n "$shell_line" ]] || fail "shell commit missing from inventory: $shell_out"
grep -q $'\tshell\t' <<<"$shell_line" || fail "app-shell commit is not marked shell: $shell_line"
grep -q $'\tvendored\t' <<<"$shell_line" && fail "app-shell commit marked vendored: $shell_line"

# --- ticket 02: a ledger SHA marked taken is already decided ---
ledger="$tmpdir/UPSTREAM_LEDGER.md"
short="${wanted:0:8}"
cat >"$ledger" <<EOF
| SHA | Subject | Ticket | State | Note |
|-----|---------|--------|-------|------|
| \`$short\` | fix(calls): recover after ICE failure | 01 | taken | Applied clean. |
EOF
ledger_out="$("$INVENTORY" --repo "$repo" --cursor "$cursor" --ledger "$ledger")"
ledger_line="$(grep "$wanted" <<<"$ledger_out" || true)"
grep -q $'\tdecided\t' <<<"$ledger_line" || fail "ledger SHA is not marked decided: $ledger_line"

# --- ticket 02: a SHA absent from the ledger is open ---
open_line="$(grep "$wanted" <<<"$out" || true)"
grep -q $'\topen\t' <<<"$open_line" || fail "SHA without a ledger is not marked open: $open_line"

# --- fetch into a cache outside the tree, no --repo ---
cache="$tmpdir/cache"
fetch_out="$("$INVENTORY" --url "$repo" --cache "$cache" --cursor "$cursor")"
grep -q "$wanted" <<<"$fetch_out" || fail "fetch inventory missing SHA $wanted: $fetch_out"
[[ -d "$cache" ]] || fail "cache directory was not created: $cache"

# --- a fetch failure exits non-zero ---
set +e
"$INVENTORY" --url "$tmpdir/does-not-exist.git" --cache "$tmpdir/bad-cache" --cursor "$cursor" >/dev/null 2>"$tmpdir/fetch.err"
fetch_status=$?
set -e
if [[ "$fetch_status" -eq 0 ]]; then
  fail "inventory succeeded when the upstream URL could not be fetched"
fi

# --- cursor file is read when --cursor is omitted ---
cursor_file="$tmpdir/UPSTREAM_CURSOR"
printf '%s\n' "$cursor" >"$cursor_file"
cursor_file_out="$("$INVENTORY" --repo "$repo" --cursor-file "$cursor_file")"
grep -q "$wanted" <<<"$cursor_file_out" || fail "cursor-file inventory missing SHA $wanted: $cursor_file_out"
grep -q "$cursor" <<<"$cursor_file_out" && fail "cursor-file inventory listed the cursor: $cursor_file_out"

# --- clone URL is read from the vendor README ---
readme="$tmpdir/README.md"
printf '%s\n' "| Upstream library | \`$repo\` (\`main\`) |" >"$readme"
readme_cache="$tmpdir/readme-cache"
readme_out="$("$INVENTORY" --readme "$readme" --cache "$readme_cache" --cursor "$cursor")"
grep -q "$wanted" <<<"$readme_out" || fail "readme URL inventory missing SHA $wanted: $readme_out"

# --- ticket 07: a commit that touches crates/browser is marked browser ---
browser_repo="$tmpdir/browser"
make_repo "$browser_repo"
commit_file "$browser_repo" "README.md" "base"
browser_cursor="$(git -C "$browser_repo" rev-parse HEAD)"
commit_file "$browser_repo" "crates/browser/src/lib.rs" "fix(sign-in): reopen the browser after quit"
browser_sha="$(git -C "$browser_repo" rev-parse HEAD)"
browser_out="$("$INVENTORY" --repo "$browser_repo" --cursor "$browser_cursor")"
browser_line="$(grep "$browser_sha" <<<"$browser_out" || true)"
[[ -n "$browser_line" ]] || fail "browser commit missing from inventory: $browser_out"
grep -q $'\tbrowser\t' <<<"$browser_line" || fail "browser commit is not marked browser: $browser_line"
grep -q $'\tshell\t' <<<"$browser_line" && fail "browser commit marked shell: $browser_line"

# --- ticket 07: a commit that touches crates/app-call is marked call-ui ---
call_repo="$tmpdir/call-ui"
make_repo "$call_repo"
commit_file "$call_repo" "README.md" "base"
call_cursor="$(git -C "$call_repo" rev-parse HEAD)"
commit_file "$call_repo" "crates/app-call/src/lib.rs" "fix(calls): gallery tiles keep the raised hand apart"
call_sha="$(git -C "$call_repo" rev-parse HEAD)"
call_out="$("$INVENTORY" --repo "$call_repo" --cursor "$call_cursor")"
call_line="$(grep "$call_sha" <<<"$call_out" || true)"
[[ -n "$call_line" ]] || fail "call-ui commit missing from inventory: $call_out"
grep -q $'\tcall-ui\t' <<<"$call_line" || fail "call-ui commit is not marked call-ui: $call_line"

# --- ticket 07: a commit that touches crates/app-composer is marked chat-ui ---
chat_repo="$tmpdir/chat-ui"
make_repo "$chat_repo"
commit_file "$chat_repo" "README.md" "base"
chat_cursor="$(git -C "$chat_repo" rev-parse HEAD)"
commit_file "$chat_repo" "crates/app-composer/src/lib.rs" "fix(composer): paste copied images"
chat_sha="$(git -C "$chat_repo" rev-parse HEAD)"
chat_out="$("$INVENTORY" --repo "$chat_repo" --cursor "$chat_cursor")"
chat_line="$(grep "$chat_sha" <<<"$chat_out" || true)"
[[ -n "$chat_line" ]] || fail "chat-ui commit missing from inventory: $chat_out"
grep -q $'\tchat-ui\t' <<<"$chat_line" || fail "chat-ui commit is not marked chat-ui: $chat_line"

# --- ticket 07: a theme-only commit on crates/app stays shell ---
theme_line="$(grep "$shell_sha" <<<"$shell_out" || true)"
grep -q $'\tshell\t' <<<"$theme_line" || fail "theme commit is not marked shell: $theme_line"

# --- ticket 07: calling plus browser stays vendored ---
mixed_repo="$tmpdir/mixed"
make_repo "$mixed_repo"
commit_file "$mixed_repo" "README.md" "base"
mixed_cursor="$(git -C "$mixed_repo" rev-parse HEAD)"
mkdir -p "$mixed_repo/crates/calling/src" "$mixed_repo/crates/browser/src"
printf 'call\n' >"$mixed_repo/crates/calling/src/lib.rs"
printf 'browser\n' >"$mixed_repo/crates/browser/src/lib.rs"
git -C "$mixed_repo" add crates/calling/src/lib.rs crates/browser/src/lib.rs
git -C "$mixed_repo" commit -q -m "fix(calls): keep the hidden browser with the call"
mixed_sha="$(git -C "$mixed_repo" rev-parse HEAD)"
mixed_out="$("$INVENTORY" --repo "$mixed_repo" --cursor "$mixed_cursor")"
mixed_line="$(grep "$mixed_sha" <<<"$mixed_out" || true)"
[[ -n "$mixed_line" ]] || fail "mixed commit missing from inventory: $mixed_out"
grep -q $'\tvendored\t' <<<"$mixed_line" || fail "calling plus browser is not marked vendored: $mixed_line"

# --- ticket 07: a chat subject on crates/app is marked chat-ui ---
subject_repo="$tmpdir/chat-subject"
make_repo "$subject_repo"
commit_file "$subject_repo" "README.md" "base"
subject_cursor="$(git -C "$subject_repo" rev-parse HEAD)"
commit_file "$subject_repo" "crates/app/src/chat.rs" "fix(chat): a message that arrives while you are away stays unread"
subject_sha="$(git -C "$subject_repo" rev-parse HEAD)"
subject_out="$("$INVENTORY" --repo "$subject_repo" --cursor "$subject_cursor")"
subject_line="$(grep "$subject_sha" <<<"$subject_out" || true)"
[[ -n "$subject_line" ]] || fail "chat subject commit missing from inventory: $subject_out"
grep -q $'\tchat-ui\t' <<<"$subject_line" || fail "chat subject on crates/app is not marked chat-ui: $subject_line"

# --- ticket 07: a sign-in subject on crates/app is marked browser ---
signin_repo="$tmpdir/signin-subject"
make_repo "$signin_repo"
commit_file "$signin_repo" "README.md" "base"
signin_cursor="$(git -C "$signin_repo" rev-parse HEAD)"
commit_file "$signin_repo" "crates/app/src/sign_in.rs" "fix(sign-in): Sign in brings the open sign-in window to the front"
signin_sha="$(git -C "$signin_repo" rev-parse HEAD)"
signin_out="$("$INVENTORY" --repo "$signin_repo" --cursor "$signin_cursor")"
signin_line="$(grep "$signin_sha" <<<"$signin_out" || true)"
grep -q $'\tbrowser\t' <<<"$signin_line" || fail "sign-in subject on crates/app is not marked browser: $signin_line"

# --- ticket 07: a calls subject on crates/app is marked call-ui ---
calls_repo="$tmpdir/calls-subject"
make_repo "$calls_repo"
commit_file "$calls_repo" "README.md" "base"
calls_cursor="$(git -C "$calls_repo" rev-parse HEAD)"
commit_file "$calls_repo" "crates/app/src/call.rs" "fix(calls): the People button shows how many people are in the call"
calls_sha="$(git -C "$calls_repo" rev-parse HEAD)"
calls_out="$("$INVENTORY" --repo "$calls_repo" --cursor "$calls_cursor")"
calls_line="$(grep "$calls_sha" <<<"$calls_out" || true)"
grep -q $'\tcall-ui\t' <<<"$calls_line" || fail "calls subject on crates/app is not marked call-ui: $calls_line"

# --- upstream moved its app crates to crates/ui: the path decides, not the subject ---
moved_repo="$tmpdir/moved-ui"
make_repo "$moved_repo"
commit_file "$moved_repo" "README.md" "base"
moved_cursor="$(git -C "$moved_repo" rev-parse HEAD)"
moved_expected=()
while read -r crate bucket; do
  commit_file "$moved_repo" "crates/ui/$crate/src/lib.rs" "fix(ui): spacing in $crate"
  moved_expected+=("$(git -C "$moved_repo" rev-parse HEAD) $crate $bucket")
done <<'CRATES'
call call-ui
call-model call-ui
composer chat-ui
conversation chat-ui
sidebar chat-ui
cards chat-ui
viewers chat-ui
people chat-ui
settings shell
CRATES
moved_out="$("$INVENTORY" --repo "$moved_repo" --cursor "$moved_cursor")"
for expected in "${moved_expected[@]}"; do
  read -r moved_sha crate bucket <<<"$expected"
  moved_line="$(grep "$moved_sha" <<<"$moved_out" || true)"
  grep -q $'\t'"$bucket"$'\t' <<<"$moved_line" || fail "crates/ui/$crate is not marked $bucket: $moved_line"
done

echo "[test-upstream-inventory] OK"
