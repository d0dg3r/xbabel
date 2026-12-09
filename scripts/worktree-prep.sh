#!/usr/bin/env bash
# Prep a ticket worktree for /implement-spec.
# Stdout is one export line, so the caller can eval it into the parent shell:
#   eval "$(./scripts/worktree-prep.sh)"
# Notes go to stderr. Each branch gets its own directory under target-shared/,
# so two worktrees with different xbabel-core sources never share one cargo dir.
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

REPO_ROOT="$(git -C "${1:-.}" rev-parse --show-toplevel 2>/dev/null || true)"
if [[ -z "${REPO_ROOT}" ]]; then
  echo "worktree-prep: not inside a git worktree" >&2
  exit 1
fi

# awk liest die Liste bis zum Ende: ein frühes `exit` schliesst die Pipe, git
# bekommt SIGPIPE, und mit pipefail endet das Skript still mit 141.
PRIMARY="$(git -C "${REPO_ROOT}" worktree list --porcelain | awk '/^worktree / && !seen {print $2; seen = 1}')"
BRANCH="$(git -C "${REPO_ROOT}" rev-parse --abbrev-ref HEAD)"
if [[ "${BRANCH}" == "HEAD" ]]; then
  BRANCH="detached-$(git -C "${REPO_ROOT}" rev-parse --short HEAD)"
fi

safe_name() {
  printf '%s' "$1" | tr '/ ' '--'
}

# Directories under target-shared/ whose branch is merged into main, or whose
# branch is already gone, and that no live worktree is compiling into.
# Cargo profile dirs (debug, release, cxxbridge) are not branch dirs.
name_disposable_target_dirs() {
  [[ -d "${BARE}" ]] || return 0
  local live="" wt_branch name b matched ancestor found dir
  while IFS= read -r wt_branch; do
    [[ -z "${wt_branch}" ]] && continue
    live+="$(safe_name "${wt_branch}")"$'\n'
  done < <(git -C "${PRIMARY}" worktree list --porcelain | awk '/^branch /{sub(/^branch refs\/heads\//,""); print}')

  local -a branches=()
  while IFS= read -r b; do
    [[ -n "${b}" ]] && branches+=("${b}")
  done < <(git -C "${PRIMARY}" for-each-ref --format='%(refname:short)' refs/heads)

  found=0
  shopt -s nullglob
  for dir in "${BARE}"/*/; do
    name="$(basename "${dir}")"
    case "${name}" in
      debug|release|cxxbridge) continue ;;
    esac
    if printf '%s\n' "${live}" | grep -qx "${name}"; then
      continue
    fi
    matched=0
    ancestor=0
    for b in "${branches[@]+"${branches[@]}"}"; do
      [[ "$(safe_name "${b}")" == "${name}" ]] || continue
      matched=1
      if git -C "${PRIMARY}" rev-parse --verify --quiet main >/dev/null \
        && git -C "${PRIMARY}" merge-base --is-ancestor "${b}" main; then
        ancestor=1
      fi
    done
    if [[ "${matched}" -eq 0 || "${ancestor}" -eq 1 ]]; then
      if [[ "${found}" -eq 0 ]]; then
        echo "worktree-prep: these target-shared directories have no worktree, and their branch is merged into main or already deleted. Removing one frees the 20 GB this compile needs:" >&2
        found=1
      fi
      echo "worktree-prep:   ${BARE}/${name}" >&2
    fi
  done
  shopt -u nullglob
}

SAFE="$(safe_name "${BRANCH}")"
while IFS= read -r other; do
  [[ -z "${other}" || "${other}" == "${BRANCH}" ]] && continue
  if [[ "$(safe_name "${other}")" == "${SAFE}" ]]; then
    SAFE="${SAFE}-$(printf '%s' "${BRANCH}" | cksum | awk '{print $1}')"
    break
  fi
done < <(git -C "${REPO_ROOT}" worktree list --porcelain | awk '/^branch /{sub(/^branch refs\/heads\//,""); print}')

TARGET="${PRIMARY}/target-shared/${SAFE}"
BARE="${PRIMARY}/target-shared"
if [[ "${TARGET}" == "${BARE}" ]]; then
  echo "worktree-prep: refusing the shared target-shared directory; two branches would compile into one cargo dir" >&2
  exit 1
fi

avail_kb="$(df -Pk "${PRIMARY}" | awk 'NR==2 {print $4}')"
need_kb=$((20 * 1024 * 1024))
if [[ "${avail_kb}" -lt "${need_kb}" ]]; then
  echo "worktree-prep: refusing to compile; less than 20 GB free. Cargo dir would be ${TARGET}" >&2
  name_disposable_target_dirs
  exit 1
fi

# --- Neues Cargo-Verzeichnis vorbefüllen -------------------------------------
# Ein leeres Verzeichnis heisst: alle Abhängigkeiten (GPUI, wgpu, matrix-sdk, …) kalt
# neu bauen. Eine Reflink-Kopie eines vorhandenen Verzeichnisses kostet auf btrfs fast
# nichts; Cargos Fingerprints bauen danach nur neu, was sich wirklich unterscheidet
# (eigene Crates in diesem Worktree-Pfad, geänderte Abhängigkeiten).
# Quelle: XBABEL_TARGET_SEED (Pfad oder «none»), sonst unter den Verzeichnissen desselben
# Specs (feat-<slug>, ticket-<slug>-NN) das mit den meisten fertigen Bibliotheken.
# Nur desselben Specs: ein fremdes Verzeichnis kann ein anderes Profil oder andere
# Abhängigkeiten haben, dann kopiert man Ballast und baut trotzdem alles neu.
# Nicht nach Zeitstempel: Cargo fasst debug/.cargo-lock bei späteren Builds nicht an,
# und ein halb gebautes Verzeichnis spart fast nichts.
pick_seed() {
  local requested="${XBABEL_TARGET_SEED:-}" slug="" dir best="" best_n=0 n
  if [[ "${requested}" == "none" ]]; then
    return 0
  fi
  if [[ -n "${requested}" ]]; then
    [[ -d "${requested}" ]] && printf '%s' "${requested}"
    return 0
  fi
  if [[ "${BRANCH}" =~ ^ticket/(.+)-[0-9]+$ || "${BRANCH}" =~ ^feat/(.+)$ ]]; then
    slug="$(safe_name "${BASH_REMATCH[1]}")"
  fi
  [[ -n "${slug}" ]] || return 0
  shopt -s nullglob
  for dir in "${BARE}/feat-${slug}" "${BARE}/ticket-${slug}-"[0-9]*; do
    [[ -d "${dir}" && "${dir}" != "${TARGET}" ]] || continue
    n="$(find "${dir}" -name '*.rlib' 2>/dev/null | wc -l)"
    if [[ "${n}" -gt "${best_n}" ]]; then
      best_n="${n}"
      best="${dir}"
    fi
  done
  shopt -u nullglob
  printf '%s' "${best}"
}

if [[ ! -d "${TARGET}" || -z "$(ls -A "${TARGET}" 2>/dev/null)" ]]; then
  mkdir -p "${TARGET}"
  SEED="$(pick_seed)"
  if [[ -n "${SEED}" ]]; then
    # Unter dem Cargo-Schloss kopieren: ein laufender Build in der Quelle
    # hinterliesse sonst halb geschriebene Artefakte.
    # shellcheck source=scripts/lib/cargo-lock.sh
    source "$(dirname "${BASH_SOURCE[0]}")/lib/cargo-lock.sh"
    xbabel_cargo_lock worktree-prep
    cp -a --reflink=auto "${SEED}/." "${TARGET}/"
    flock -u 9
    echo "worktree-prep: seeded from ${SEED} (reflink copy; cargo rebuilds only what differs)" >&2
  fi
fi

printf 'export CARGO_TARGET_DIR=%q\n' "${TARGET}"
echo "worktree-prep: CARGO_TARGET_DIR=${TARGET}" >&2
echo "worktree-prep: Teams Engine is in-tree (vendor/teams-engine); no sibling link" >&2
echo "worktree-prep: discard Cargo.lock path-dep noise; never commit it from a ticket worktree" >&2
