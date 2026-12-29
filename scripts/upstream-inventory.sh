#!/usr/bin/env bash
# Zweck: Commits der Upstream-Bibliothek nach dem Cursor listen (SHA, Subject, Pfade).
# Aufruf: ./scripts/upstream-inventory.sh --repo <git-dir> --cursor <sha>
# Kontext: Tageslauf und Tests. Ohne --repo holt das Skript main in den XDG-Cache.
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

repo=""
cursor=""
ledger=""
url=""
cache=""
cursor_file=""
readme=""
ROOT="$(cd "$(dirname "$0")/.." && pwd)"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --repo)
      repo="${2:?--repo needs a path}"
      shift 2
      ;;
    --cursor)
      cursor="${2:?--cursor needs a SHA}"
      shift 2
      ;;
    --ledger)
      ledger="${2:?--ledger needs a path}"
      shift 2
      ;;
    --url)
      url="${2:?--url needs a git URL or path}"
      shift 2
      ;;
    --cache)
      cache="${2:?--cache needs a path}"
      shift 2
      ;;
    --cursor-file)
      cursor_file="${2:?--cursor-file needs a path}"
      shift 2
      ;;
    --readme)
      readme="${2:?--readme needs a path}"
      shift 2
      ;;
    *)
      echo "unknown argument: $1" >&2
      exit 2
      ;;
  esac
done

if [[ -z "$cursor" ]]; then
  if [[ -z "$cursor_file" ]]; then
    cursor_file="$ROOT/vendor/teams-engine/UPSTREAM_CURSOR"
  fi
  if [[ ! -f "$cursor_file" ]]; then
    echo "cursor file missing: $cursor_file" >&2
    exit 1
  fi
  cursor="$(tr -d '[:space:]' <"$cursor_file")"
fi

if [[ -z "$ledger" ]]; then
  ledger="$ROOT/vendor/teams-engine/UPSTREAM_LEDGER.md"
fi

if [[ -z "$cursor" ]]; then
  echo "usage: $0 --repo <git-dir> --cursor <sha> [--ledger <file>]" >&2
  echo "   or: $0 --url <git-url> --cache <dir> --cursor <sha> [--ledger <file>]" >&2
  exit 2
fi

if [[ -z "$repo" ]]; then
  if [[ -z "$url" ]]; then
    if [[ -z "$readme" ]]; then
      readme="$ROOT/vendor/teams-engine/README.md"
    fi
    if [[ ! -f "$readme" ]]; then
      echo "vendor README missing: $readme" >&2
      exit 1
    fi
    url="$(sed -n 's/^| Upstream library | `\([^`]*\)`.*/\1/p' "$readme" | head -n 1)"
  fi
  if [[ -z "$cache" ]]; then
    cache="${XDG_CACHE_HOME:-$HOME/.cache}/xbabel/upstream-library"
  fi
  if [[ -z "$url" || -z "$cache" ]]; then
    echo "need --repo, or an upstream URL and cache" >&2
    exit 2
  fi
  mkdir -p "$(dirname "$cache")"
  if [[ -d "$cache/.git" ]] || git -C "$cache" rev-parse --git-dir >/dev/null 2>&1; then
    git -C "$cache" fetch -q --prune origin main
    git -C "$cache" checkout -q -B main origin/main
  else
    git clone -q --branch main "$url" "$cache"
  fi
  repo="$cache"
fi

if ! git -C "$repo" rev-parse --verify -q "${cursor}^{commit}" >/dev/null; then
  echo "cursor is not a commit in $repo: $cursor" >&2
  exit 1
fi

tip="$(git -C "$repo" rev-parse --verify -q "main^{commit}" || true)"
if [[ -z "$tip" ]]; then
  echo "upstream main is missing in $repo" >&2
  exit 1
fi

vendored_prefixes=(
  crates/session/
  crates/chatsvc/
  crates/calling/
  vendor/webrtc-sys/
  vendor/libwebrtc/
  vendor/deep_filter/
)

is_vendored_path() {
  local path="$1" prefix
  for prefix in "${vendored_prefixes[@]}"; do
    [[ "$path" == "$prefix"* ]] && return 0
  done
  return 1
}

is_browser_path() {
  local path="$1"
  [[ "$path" == crates/browser/* || "$path" == crates/webview/* ]]
}

# Upstream hat seine App-Crates von crates/app-* nach crates/ui/* verschoben (3e8efc07).
# Beide Formen bleiben: das Inventar liest auch Commits von vor dem Umzug.
is_call_ui_path() {
  local path="$1"
  [[ "$path" == crates/app-call/* || "$path" == crates/app-call-model/* \
    || "$path" == crates/ui/call/* || "$path" == crates/ui/call-model/* ]]
}

is_chat_ui_path() {
  local path="$1"
  [[ "$path" == crates/app-composer/* \
    || "$path" == crates/app-conversation/* \
    || "$path" == crates/app-sidebar/* \
    || "$path" == crates/app-cards/* \
    || "$path" == crates/app-viewers/* \
    || "$path" == crates/app-people/* \
    || "$path" == crates/ui/composer/* \
    || "$path" == crates/ui/conversation/* \
    || "$path" == crates/ui/sidebar/* \
    || "$path" == crates/ui/cards/* \
    || "$path" == crates/ui/viewers/* \
    || "$path" == crates/ui/people/* ]]
}

bucket_from_subject() {
  local subject="$1"
  if grep -E -i -q 'sign-in|firefox|\bzen\b|browser|webview' <<<"$subject"; then
    printf 'browser'
  elif grep -E -i -q '\bcalls?\b|meeting|shar(e|ing)|gallery|caption' <<<"$subject"; then
    printf 'call-ui'
  elif grep -E -i -q 'chat|composer|mention|channel|emoji|reaction|sidebar|profile' <<<"$subject"; then
    printf 'chat-ui'
  else
    printf 'shell'
  fi
}

ledger_decision() {
  local sha="$1"
  local short="${sha:0:8}"
  if [[ -z "$ledger" || ! -f "$ledger" ]]; then
    printf 'open'
    return
  fi
  if grep -E -q "\| \`${short}\` .*\| (taken|adapted|skipped)" "$ledger"; then
    printf 'decided'
  else
    printf 'open'
  fi
}

while IFS= read -r sha; do
  [[ -n "$sha" ]] || continue
  subject="$(git -C "$repo" log -1 --format='%s' "$sha")"
  vendored="shell"
  paths=""
  saw_browser=0
  saw_call_ui=0
  saw_chat_ui=0
  while IFS= read -r path; do
    [[ -n "$path" ]] || continue
    if [[ -n "$paths" ]]; then
      paths="${paths},${path}"
    else
      paths="$path"
    fi
    if is_vendored_path "$path"; then
      vendored="vendored"
    elif is_browser_path "$path"; then
      saw_browser=1
    elif is_call_ui_path "$path"; then
      saw_call_ui=1
    elif is_chat_ui_path "$path"; then
      saw_chat_ui=1
    fi
  done < <(git -C "$repo" diff-tree --no-commit-id --name-only -r "$sha")
  if [[ "$vendored" != "vendored" && "$saw_browser" -eq 1 ]]; then
    vendored="browser"
  elif [[ "$vendored" != "vendored" && "$saw_call_ui" -eq 1 ]]; then
    vendored="call-ui"
  elif [[ "$vendored" != "vendored" && "$saw_chat_ui" -eq 1 ]]; then
    vendored="chat-ui"
  elif [[ "$vendored" == "shell" ]]; then
    vendored="$(bucket_from_subject "$subject")"
  fi
  decision="$(ledger_decision "$sha")"
  printf '%s\t%s\t%s\t%s\t%s\n' "$sha" "$subject" "$vendored" "$decision" "$paths"
done < <(git -C "$repo" rev-list --reverse --no-merges "${cursor}..${tip}")
