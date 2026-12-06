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

PRIMARY="$(git -C "${REPO_ROOT}" worktree list --porcelain | awk '/^worktree /{print $2; exit}')"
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

mkdir -p "${TARGET}"
printf 'export CARGO_TARGET_DIR=%q\n' "${TARGET}"
echo "worktree-prep: CARGO_TARGET_DIR=${TARGET}" >&2
echo "worktree-prep: Teams Engine is in-tree (vendor/teams-engine); no sibling link" >&2
echo "worktree-prep: discard Cargo.lock path-dep noise; never commit it from a ticket worktree" >&2
