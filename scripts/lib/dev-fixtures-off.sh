#!/usr/bin/env bash
# Zweck: Die Dev-Fixtures (Cargo-Feature `screenshot-fixtures`) kommen nie in einen
#        Release-Build. Gibt jede Stelle aus, die sie einschaltet: PKGBUILD und
#        Release-Workflows (Feature-Name oder --all-features) und die Default-Features
#        der App-Crate. Leer heisst sauber.
# Aufruf: source scripts/lib/dev-fixtures-off.sh; dev_fixtures_release_hits <root>
# Kontext: docs/specs/readme-screenshots/spec.md; Test: scripts/test-guardrail-dev-fixtures.sh
dev_fixtures_release_hits() {
  local root="${1:?root required}"
  local file
  # --- Paket und Release-Workflows ---------------------------------------------
  for file in packaging/arch/PKGBUILD packaging/deb/build.sh packaging/rpm/build.sh \
    packaging/flatpak/io.github.d0dg3r.xbabel.yml \
    .forgejo/workflows/release.yml .github/workflows/release.yml .github/workflows/nightly.yml; do
    if [[ -f "$root/$file" ]]; then
      rg -n -H -e 'screenshot-fixtures' -e '--all-features' "$root/$file" || true
    fi
  done
  # --- Default-Features der App-Crate (auch über mehrere Zeilen) -----------------
  local manifest="$root/crates/xbabel-app/Cargo.toml"
  if [[ -f "$manifest" ]]; then
    awk '
      /^\[/ { section = $0; in_default = 0 }
      section == "[features]" && /^default[ \t]*=/ { in_default = 1 }
      in_default { print FILENAME ":" FNR ":" $0; if ($0 ~ /\]/) in_default = 0 }
    ' "$manifest" | rg 'screenshot-fixtures' || true
  fi
}
