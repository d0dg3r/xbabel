#!/usr/bin/env bash
# Living-tree scan: no onboarding doc or Hub Cargo.toml may require a sibling Teams library checkout (ADR-0021).
# Allowlist: docs/adr/** (historical ownership), vendor/teams-engine/**, this lib, and the clone-only test fixture.
teams_engine_clone_only_hits() {
  local root="${1:?root required}"
  local sibling_lib_path
  sibling_lib_path=$(printf '%s%s%s' '../' 'rusty' '-teams')
  # Any <owner>/teams-engine path or URL is an external checkout; only the in-tree vendor/teams-engine is not.
  local external_checkout_path
  external_checkout_path='(?<!vendor)/teams-engine(?![\w-])'

  rg -n -P -e "${sibling_lib_path}|${external_checkout_path}" \
    --glob '*.md' \
    --glob 'Cargo.toml' \
    --glob '!docs/adr/**' \
    --glob '!vendor/teams-engine/**' \
    --glob '!scripts/lib/teams-engine-clone-only.sh' \
    --glob '!docs/specs/teams-engine-in-tree/**' \
    "$root" 2>/dev/null || true
}