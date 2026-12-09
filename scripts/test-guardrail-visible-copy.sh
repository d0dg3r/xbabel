#!/usr/bin/env bash
# Zweck: Beweist die Visible-copy-Guardrail (CODING_STANDARDS.md «Visible copy») auf Fixtures.
# Aufruf: ./scripts/test-guardrail-visible-copy.sh
# Kontext: Ticket obsidian-craft-pass-2/02. Erwartet drei Fehlschläge (Glossar-Bezeichner,
# rohe Provider-Account-Id, gewachsene Allowlist) und einen grünen Lauf auf dem echten Baum.
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck source=scripts/lib/visible-copy.sh
source "$ROOT/scripts/lib/visible-copy.sh"

tmpdir="$(mktemp -d)"
trap 'rm -rf "$tmpdir"' EXIT

# Fixture-Baum: ein Glossar mit einem zusammengesetzten und einem einfachen Begriff,
# eine Catalog-Datei, eine leere Allowlist.
make_fixture() {
  local root="$1"
  mkdir -p "$root/crates/xbabel-app/src/controller"
  cat >"$root/GLOSSARY.md" <<'EOF'
**SpeedDial**:
A saved number.

**Person**:
A human.
EOF
  : >"$root/allow.txt"
}

expect_fail() {
  local name="$1" root="$2"
  local out
  if out="$(visible_copy_violations "$root" "$root/allow.txt")"; then
    echo "[$name] expected the visible-copy check to fail, it passed" >&2
    exit 1
  fi
  if [[ -z "$out" ]]; then
    echo "[$name] check failed without naming the violation" >&2
    exit 1
  fi
}

# 1) Zusammengesetzter Glossar-Bezeichner in einem Catalog-String.
glossary_root="$tmpdir/glossary"
make_fixture "$glossary_root"
cat >"$glossary_root/crates/xbabel-app/src/controller/dial.rs" <<'EOF'
fn label() -> &'static str {
    "Save SpeedDial"
}
EOF
expect_fail glossary "$glossary_root"

# Ein einfacher Glossar-Begriff (Person) bleibt erlaubt.
plain_root="$tmpdir/plain"
make_fixture "$plain_root"
cat >"$plain_root/crates/xbabel-app/src/controller/people.rs" <<'EOF'
fn label() -> &'static str {
    "Add Person"
}
EOF
if ! visible_copy_violations "$plain_root" "$plain_root/allow.txt" >/dev/null; then
  echo "[plain] a plain-word glossary term must stay allowed" >&2
  exit 1
fi

# 2) Rohe Provider-Account-Id provider:kind:n.
raw_root="$tmpdir/raw-id"
make_fixture "$raw_root"
cat >"$raw_root/crates/xbabel-app/src/controller/sources.rs" <<'EOF'
fn label() -> &'static str {
    "Sources: teams:org:4 (Work)"
}
EOF
expect_fail raw-id "$raw_root"

# Allowlisted hit passt (die Zeile ist Datei + Literal).
printf '%s\n' 'crates/xbabel-app/src/controller/sources.rs "Sources: teams:org:4 (Work)"' >"$raw_root/allow.txt"
if ! visible_copy_violations "$raw_root" "$raw_root/allow.txt" >/dev/null; then
  echo "[raw-id allowlisted] an allowlisted row must pass" >&2
  exit 1
fi

# 3) Allowlist wächst: Zeile, die der Baum nicht braucht.
grow_root="$tmpdir/grow"
make_fixture "$grow_root"
cat >"$grow_root/crates/xbabel-app/src/controller/dial.rs" <<'EOF'
fn label() -> &'static str {
    "Save"
}
EOF
printf '%s\n' 'crates/xbabel-app/src/controller/dial.rs "Save SpeedDial"' >"$grow_root/allow.txt"
expect_fail grow "$grow_root"

# Echter Baum mit der echten Allowlist ist grün.
if ! visible_copy_violations "$ROOT" "$ROOT/scripts/guard-allowlists/visible-copy.txt"; then
  echo "[real tree] visible-copy check must pass on the real tree" >&2
  exit 1
fi

echo "[test-guardrail-visible-copy] OK"
