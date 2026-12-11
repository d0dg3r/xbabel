#!/usr/bin/env bash
# Zweck: Wendet die Ersetzungsliste (ADR-0037) auf die getrackten Dateien des aktuellen
#   Arbeitsbaums an, genau wie rewrite-history.sh sie auf die Historie anwendet: gleiches
#   Format (git filter-repo --replace-text), gleicher Parser, gleiche Reihenfolge
#   (erst alle Literale, dann alle Regexe), Binärdateien (NUL in den ersten 8 KiB) bleiben.
# Aufruf: scripts/dev/public-release/sweep-tree.sh <ersetzungsliste> [repo-root]
#   Beispiel: scripts/dev/public-release/sweep-tree.sh ~/.config/xbabel-release/replacements.txt
# Kontext: Ändert nur Dateien im Arbeitsbaum, committet nichts. Die Liste enthält echte
#   Adressen: sie muss ausserhalb des Repos liegen und wird nie ausgegeben; die Ausgabe
#   nennt nur Zahlen. Test: scripts/dev/public-release/test-sweep-tree.sh
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

die() { echo "sweep-tree: $*" >&2; exit 1; }

# shellcheck source=scripts/lib/release-list-guard.sh
source "$(cd "$(dirname "$0")/../../lib" && pwd)/release-list-guard.sh"

[[ $# -ge 1 && $# -le 2 ]] || die "usage: sweep-tree.sh <replacements> [repo-root]"
list="$1"
[[ -f "$list" ]] || die "replacement list not found: $list"
list="$(realpath "$list")"
repo="$(git -C "${2:-.}" rev-parse --show-toplevel 2>/dev/null)" || die "not a git work tree: ${2:-.}"

# --- Die Liste darf weder im Checkout noch im gemeinsamen .git liegen ---
release_list_inside_repo "$list" "$repo" \
  && die "replacement list lies inside the repository; keep it outside (e.g. ~/.config/xbabel-release/)"

# --- Ersetzen mit dem Parser von git-filter-repo (gleiche Semantik wie die Historie) ---
python3 -I -c 'import git_filter_repo' 2>/dev/null \
  || die "git-filter-repo (python module) not found; install it first (Arch: pacman -S git-filter-repo)"

git -C "$repo" ls-files -z | python3 -I -c '
import os, sys
from git_filter_repo import FilteringOptions

repo, listfile = sys.argv[1], sys.argv[2]
rules = FilteringOptions.get_replace_text(listfile.encode())
paths = [p for p in sys.stdin.buffer.read().split(b"\0") if p]
changed = 0
for rel in paths:
    path = os.path.join(repo.encode(), rel)
    if os.path.islink(path) or not os.path.isfile(path):
        continue
    with open(path, "rb") as f:
        data = f.read()
    if b"\0" in data[0:8192]:
        continue
    new = data
    for literal, replacement in rules["literals"]:
        new = new.replace(literal, replacement)
    for regex, replacement in rules["regexes"]:
        new = regex.sub(replacement, new)
    if new != data:
        with open(path, "wb") as f:
            f.write(new)
        changed += 1
print("sweep-tree: %d file%s changed of %d tracked" % (changed, "" if changed == 1 else "s", len(paths)))
' "$repo" "$list"
