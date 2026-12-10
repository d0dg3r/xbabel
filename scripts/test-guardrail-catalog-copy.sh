#!/usr/bin/env bash
# Zweck: Beweist die Guardrail «InterfaceLanguage catalog copy» auf Fixtures.
# Aufruf: ./scripts/test-guardrail-catalog-copy.sh
# Kontext: Der Katalog ist ein Ordner (controller/interface_language/). Ein `[[ -f ]]` auf die
# alte Datei übersprang die Prüfung still. Erwartet zwei Fehlschläge (Thread-Satz,
# draft-Methode ohne proposal) in einem Fixture-Ordner und einen grünen Lauf auf dem echten Baum.
set -euo pipefail

export PATH="/usr/bin:/bin:/usr/local/bin:/usr/sbin:/sbin:${PATH:-}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck source=scripts/lib/catalog-copy.sh
source "$ROOT/scripts/lib/catalog-copy.sh"

tmpdir="$(mktemp -d)"
trap 'rm -rf "$tmpdir"' EXIT

# --- Fixture: ein Katalog-Ordner mit einer Kind-Datei -----------------------
mkdir -p "$tmpdir/thread/interface_language"
cat >"$tmpdir/thread/interface_language/copy_hub.rs" <<'EOF'
fn chats_open_label() -> &'static str { "Open Thread" }
EOF
if out="$(catalog_copy_violations "$tmpdir/thread/interface_language")"; then
  echo "expected a Thread sentence in a catalog child file to fail" >&2
  exit 1
fi
grep -q 'copy_hub.rs' <<<"$out" || { echo "hit does not name the child file: $out" >&2; exit 1; }

mkdir -p "$tmpdir/draft/interface_language"
cat >"$tmpdir/draft/interface_language/copy_hub_2.rs" <<'EOF'
pub fn settings_draft_heading(&self) -> &'static str { "Entwurf" }
EOF
if catalog_copy_violations "$tmpdir/draft/interface_language" >/dev/null; then
  echo "expected a settings_*draft* method without proposal to fail" >&2
  exit 1
fi

# --- Echter Baum: grün --------------------------------------------------------
if ! out="$(catalog_copy_violations "$ROOT/crates/xbabel-app/src/controller/interface_language")"; then
  echo "real catalog reported hits:" >&2
  echo "$out" >&2
  exit 1
fi

echo "[test-guardrail-catalog-copy] OK"
