#!/usr/bin/env bash
# Prep a ticket worktree for /implement-spec.
# Stdout is one export line, so the caller can eval it into the parent shell:
#   eval "$(./scripts/worktree-prep.sh)"
# Notes go to stderr. Each branch gets its own directory under target-shared/,
# so two worktrees with different xbabel-core sources never share one cargo dir.
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

# --clean räumt nur auf: nach dem Merge eines Tickets, ohne neues Cargo-Verzeichnis
# und ohne die 20-GB-Schranke. Der Worktree des Tickets darf stehen bleiben.
CLEAN_ONLY=0
PREP_ARG="${1:-.}"
if [[ "${PREP_ARG}" == "--clean" ]]; then
  CLEAN_ONLY=1
  PREP_ARG="."
fi

REPO_ROOT="$(git -C "${PREP_ARG}" rev-parse --show-toplevel 2>/dev/null || true)"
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

# Namen der Cargo-Verzeichnisse, in die ein lebender Worktree baut: der Branch-Name,
# dieselbe Form mit cksum-Endung (Kollision zweier Branches, unten) und
# detached-<sha> für Worktrees ohne Branch.
live_target_names() {
  local key value
  while read -r key value; do
    case "${key}" in
      branch)
        value="${value#refs/heads/}"
        safe_name "${value}"
        printf '\n'
        printf '%s-%s\n' "$(safe_name "${value}")" "$(printf '%s' "${value}" | cksum | awk '{print $1}')"
        ;;
      HEAD)
        printf 'detached-%s\n' "$(git -C "${PRIMARY}" rev-parse --short "${value}")"
        ;;
    esac
  done < <(git -C "${PRIMARY}" worktree list --porcelain)
}

# Baut gerade ein Prozess in dieses Verzeichnis? (CARGO_TARGET_DIR im Environment)
target_dir_busy() {
  local dir="$1" env_file
  for env_file in /proc/[0-9]*/environ; do
    [[ -r "${env_file}" ]] || continue
    if grep -qxF -e "CARGO_TARGET_DIR=${dir}" -e "CARGO_TARGET_DIR=${dir}/" \
      < <(tr '\0' '\n' <"${env_file}"); then
      return 0
    fi
  done
  return 1
}

# ticket/<slug>-NN gilt als erledigt, wenn sein Tipp in feat/<slug> liegt UND
# die Issue-Datei auf feat/<slug> Status done trägt. Nur der Vorfahr reicht nicht:
# ein frisch angelegtes Ticket zeigt noch auf denselben Commit wie feat.
# Der Worktree darf bis zum Spec-Ende stehen; das Cargo-Verzeichnis nicht.
ticket_merged_into_feat() {
  local b="$1" slug feat num issue
  local suffix='([0-9]+[a-z]?|review-fix)'
  [[ "${b}" =~ ^ticket/(.+)-${suffix}$ ]] || return 1
  slug="${BASH_REMATCH[1]}"
  num="${BASH_REMATCH[2]}"
  feat="feat/${slug}"
  git -C "${PRIMARY}" rev-parse --verify --quiet "${feat}" >/dev/null || return 1
  git -C "${PRIMARY}" merge-base --is-ancestor "${b}" "${feat}" || return 1
  issue="$(git -C "${PRIMARY}" ls-tree --name-only "${feat}" -- "docs/specs/${slug}/issues/" \
    | grep -E "/${num}-[^/]+\\.md$" | head -n 1 || true)"
  [[ -n "${issue}" ]] || return 1
  git -C "${PRIMARY}" show "${feat}:${issue}" | grep -q '^\*\*Status:\*\* done'
}

# Verzeichnisse unter target-shared/, deren Branch weg ist, in main liegt, oder
# als Ticket schon in feat/<slug> liegt. Ein lebender Worktree schützt nur ein
# noch offenes Ticket. Ein laufender Build schützt immer.
# Cargo-Profilordner (debug, release, cxxbridge) sind keine Branch-Verzeichnisse.
disposable_target_dirs() {
  [[ -d "${BARE}" ]] || return 0
  local live name b matched ancestor merged_ticket dir
  live="$(live_target_names)"
  local -a branches=()
  while IFS= read -r b; do
    [[ -n "${b}" ]] && branches+=("${b}")
  done < <(git -C "${PRIMARY}" for-each-ref --format='%(refname:short)' refs/heads)

  shopt -s nullglob
  for dir in "${BARE}"/*/; do
    dir="${dir%/}"
    name="$(basename "${dir}")"
    case "${name}" in
      debug|release|cxxbridge) continue ;;
    esac
    [[ -n "${TARGET}" && "${dir}" == "${TARGET}" ]] && continue
    matched=0
    ancestor=0
    merged_ticket=0
    for b in "${branches[@]+"${branches[@]}"}"; do
      [[ "$(safe_name "${b}")" == "${name}" ]] || continue
      matched=1
      if git -C "${PRIMARY}" rev-parse --verify --quiet main >/dev/null \
        && git -C "${PRIMARY}" merge-base --is-ancestor "${b}" main; then
        ancestor=1
      fi
      if ticket_merged_into_feat "${b}"; then
        merged_ticket=1
      fi
    done
    # Here-String statt `printf | grep -q`: mit pipefail kann der Pipe-Abbruch
    # einen Treffer als Fehlschlag melden, und ein lebendes Verzeichnis ginge verloren.
    if grep -qxF "${name}" <<<"${live}" && [[ "${merged_ticket}" -eq 0 ]]; then
      continue
    fi
    [[ "${matched}" -eq 0 || "${ancestor}" -eq 1 || "${merged_ticket}" -eq 1 ]] || continue
    target_dir_busy "${dir}" && continue
    printf '%s\n' "${dir}"
  done
  shopt -u nullglob
}

# Verwaiste Verzeichnisse löschen. Cargo räumt nie selbst auf, und nach einem
# fertigen Ticket blieben sonst 20–100 GB pro Ticket liegen.
# XBABEL_KEEP_TARGET_DIRS=1 lässt alles stehen.
remove_disposable_target_dirs() {
  [[ "${XBABEL_KEEP_TARGET_DIRS:-0}" == "1" ]] && return 0
  local dir
  while IFS= read -r dir; do
    [[ -n "${dir}" ]] || continue
    rm -rf -- "${dir}"
    echo "worktree-prep: removed ${dir} (branch merged into feat or main, or gone; no build running)" >&2
  done < <(disposable_target_dirs)
}

if [[ "${CLEAN_ONLY}" -eq 1 ]]; then
  PRIMARY="$(git -C "${REPO_ROOT}" worktree list --porcelain | awk '/^worktree / && !seen {print $2; seen = 1}')"
  BARE="${PRIMARY}/target-shared"
  TARGET=""
  remove_disposable_target_dirs
  exit 0
fi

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
  # Ticket-Suffix: Nummer (01), Nummer mit Buchstabe (11b) oder review-fix.
  local suffix='([0-9]+[a-z]?|review-fix)'
  if [[ "${BRANCH}" =~ ^ticket/(.+)-${suffix}$ || "${BRANCH}" =~ ^feat/(.+)$ ]]; then
    slug="$(safe_name "${BASH_REMATCH[1]}")"
  fi
  [[ -n "${slug}" ]] || return 0
  shopt -s nullglob
  for dir in "${BARE}/feat-${slug}" "${BARE}/ticket-${slug}-"*; do
    [[ -d "${dir}" && "${dir}" != "${TARGET}" ]] || continue
    # ticket-foo-bar-01 passt auf das Glob von «foo», gehört aber zum Spec «foo-bar».
    if [[ "${dir}" == "${BARE}/ticket-${slug}-"* && ! "${dir#"${BARE}/ticket-${slug}-"}" =~ ^${suffix}$ ]]; then
      continue
    fi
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
    # Unter Cargos eigenem Schloss der Quelle kopieren (flock auf debug/.cargo-lock,
    # das Cargo während eines Builds hält): ein laufender Build hinterliesse sonst
    # halb geschriebene Artefakte. Das xbabel-Schloss hilft hier nicht, es hat zwei Bahnen.
    if [[ -f "${SEED}/debug/.cargo-lock" ]]; then
      if ! flock -n "${SEED}/debug/.cargo-lock" true; then
        echo "worktree-prep: waiting for the cargo build in ${SEED} to finish before copying" >&2
      fi
      flock "${SEED}/debug/.cargo-lock" cp -a --reflink=auto "${SEED}/." "${TARGET}/"
    else
      cp -a --reflink=auto "${SEED}/." "${TARGET}/"
    fi
    echo "worktree-prep: seeded from ${SEED} (reflink copy; cargo rebuilds only what differs)" >&2
  fi
fi

# Erst nach dem Vorbefüllen aufräumen: ein fertiges Ticket desselben Specs ist
# oft die beste Vorlage.
remove_disposable_target_dirs

avail_kb="$(df -Pk "${PRIMARY}" | awk 'NR==2 {print $4}')"
need_kb=$((20 * 1024 * 1024))
if [[ "${avail_kb}" -lt "${need_kb}" ]]; then
  echo "worktree-prep: refusing to compile; less than 20 GB free. Cargo dir would be ${TARGET}" >&2
  exit 1
fi

printf 'export CARGO_TARGET_DIR=%q\n' "${TARGET}"
echo "worktree-prep: CARGO_TARGET_DIR=${TARGET}" >&2
echo "worktree-prep: Teams Engine is in-tree (vendor/teams-engine); no sibling link" >&2
echo "worktree-prep: discard Cargo.lock path-dep noise; never commit it from a ticket worktree" >&2
