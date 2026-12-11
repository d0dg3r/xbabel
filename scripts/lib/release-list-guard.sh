#!/usr/bin/env bash
# Zweck: Gemeinsamer Wächter der Public-Release-Skripte (ADR-0037): Die Ersetzungsliste
#        enthält echte Adressen und darf weder im Checkout noch im gemeinsamen .git des
#        Repositorys liegen (auch nicht über einen verlinkten Worktree).
# Aufruf: source scripts/lib/release-list-guard.sh
#         release_list_inside_repo <liste> <repo>   # Exit 0 = liegt drin (ablehnen)
#         <liste> ist ein absoluter Pfad (realpath), <repo> Checkout-Wurzel oder Bare-Git-Dir.
# Kontext: scripts/dev/public-release/rewrite-history.sh und sweep-tree.sh; Tests dort
#          (test-rewrite-history.sh, test-sweep-tree.sh). Gibt nie den Inhalt der Liste aus.
release_list_inside_repo() {
  local list="${1:?list required}" repo="${2:?repo required}" common root
  # --path-format=absolute: sonst ist .git relativ zu <repo>, nicht zum aktuellen Verzeichnis.
  common="$(realpath "$(git -C "$repo" rev-parse --path-format=absolute --git-common-dir)")"
  for root in "$(realpath "$repo")" "$common"; do
    if [[ "$list" == "$root" || "$list" == "$root"/* ]]; then
      return 0
    fi
  done
  return 1
}
