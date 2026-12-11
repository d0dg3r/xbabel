#!/usr/bin/env bash
# Zweck: Schreibt die Historie von `main` für das öffentliche Repository um (ADR-0037).
#   Ersetzt laut Ersetzungsliste (git filter-repo --replace-text) und setzt jeden
#   Autor und Committer auf die GitHub-Noreply-Identität.
# Aufruf: scripts/dev/public-release/rewrite-history.sh <ersetzungsliste> <quell-repo> <zielverzeichnis>
#   Beispiel: scripts/dev/public-release/rewrite-history.sh \
#     ~/.config/xbabel-release/replacements.txt . ../xbabel-public.git
# Kontext: Arbeitet nur auf einem frischen Bare-Klon von `main` im Zielverzeichnis;
#   das Quell-Repository und sein Checkout bleiben unverändert. Pushen gehört nicht hierher.
#   Die Liste liegt ausserhalb des Repos und wird nie ausgegeben.
#   XBABEL_GIT_FILTER_REPO überschreibt den Befehl git-filter-repo (nur für den Test).
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

NOREPLY_NAME="d0dg3r"
NOREPLY_EMAIL="5613114+d0dg3r@users.noreply.github.com"

die() { echo "rewrite-history: $*" >&2; exit 1; }

# shellcheck source=scripts/lib/release-list-guard.sh
source "$(cd "$(dirname "$0")/../../lib" && pwd)/release-list-guard.sh"

# git-filter-repo ist eine Abhängigkeit (docs/setup/release.md). Für Tests überschreibbar.
filter_repo="${XBABEL_GIT_FILTER_REPO:-git-filter-repo}"
command -v "$filter_repo" >/dev/null 2>&1 \
  || die "git-filter-repo not found; install it first (Arch: pacman -S git-filter-repo)"

[[ $# -eq 3 ]] || die "usage: rewrite-history.sh <replacements> <source-repo> <target-dir>"
list="$1" source="$2" target="$3"

[[ -f "$list" ]] || die "replacement list not found: $list"
list="$(realpath "$list")"
source="$(git -C "$source" rev-parse --show-toplevel 2>/dev/null || git -C "$source" rev-parse --absolute-git-dir)" \
  || die "not a git repository: $2"
# Die Liste enthält echte Adressen: sie darf nie im Quell-Repository (Checkout oder .git) liegen.
release_list_inside_repo "$list" "$source" \
  && die "replacement list lies inside the source repository; keep it outside (e.g. ~/.config/xbabel-release/)"
[[ ! -e "$target" ]] || die "target already exists: $target"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# --- Frischer Bare-Klon nur von main (keine Tags, keine anderen Zweige) ---
git clone -q --bare --no-local --single-branch --branch main --no-tags "$source" "$target"

# --- Mailmap: jede vorkommende Identität auf die Noreply-Identität ---
mailmap="$work/mailmap"
git -C "$target" log --all --format='%an <%ae>%n%cn <%ce>' | sort -u |
  while IFS= read -r ident; do
    printf '%s <%s> %s\n' "$NOREPLY_NAME" "$NOREPLY_EMAIL" "$ident"
  done >"$mailmap"

# --- Umschreiben: Dateiinhalte (--replace-text) und Commit-Nachrichten (--replace-message) ---
(cd "$target" && "$filter_repo" --force --quiet --replace-text "$list" --replace-message "$list" --mailmap "$mailmap")

# --- Prüfung: keine linke Seite der Liste darf übrig sein ---
# Nur Zeilennummern melden, nie den Inhalt der Liste.

# glob_in_history <glob> <datei>: Exit 0, wenn der Glob in der Datei trifft, 1 wenn nicht,
# 2 wenn er sich nicht prüfen lässt. Übersetzt mit glob_to_regex aus git-filter-repo selbst,
# also genau so, wie --replace-text ihn anwendet. Keine Ausgabe: die Liste bleibt geheim.
glob_in_history() {
  python3 -I -c '
import re, sys
try:
    from git_filter_repo import glob_to_regex
    with open(sys.argv[2], "rb") as dump:
        found = re.search(glob_to_regex(sys.argv[1].encode()), dump.read())
except BaseException:
    sys.exit(2)
sys.exit(0 if found else 1)
' "$1" "$2" 2>/dev/null
}

dump="$work/history.txt"
git -C "$target" log -p --all --format=fuller >"$dump"
remaining=0
lineno=0
while IFS= read -r line || [[ -n "$line" ]]; do
  lineno=$((lineno + 1))
  [[ -z "$line" || "$line" == \#* ]] && continue
  lhs="${line%%==>*}"
  case "$lhs" in
    regex:*) grep -qE -- "${lhs#regex:}" "$dump" || continue ;;
    glob:*)
      found=0
      glob_in_history "${lhs#glob:}" "$dump" || found=$?
      [[ $found -eq 1 ]] && continue
      [[ $found -eq 0 ]] || die "cannot check the glob rule of list line $lineno (git-filter-repo python module?)" ;;
    literal:*) grep -qF -- "${lhs#literal:}" "$dump" || continue ;;
    *) grep -qF -- "$lhs" "$dump" || continue ;;
  esac
  echo "rewrite-history: left-hand side of list line $lineno still in history" >&2
  remaining=$((remaining + 1))
done <"$list"
[[ $remaining -eq 0 ]] || die "$remaining list entries remain in the rewritten history"

echo "rewrite-history: OK ($(git -C "$target" rev-list --count --all) commits on main in $target)"
