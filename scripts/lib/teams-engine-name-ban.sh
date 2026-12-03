#!/usr/bin/env bash
# Teams Engine in-tree scrub: scan ROOT for banned upstream product name strings.
# Allowlist: docs/adr/**, vendor/teams-engine/NOTICE, vendor/teams-engine/README.md
teams_engine_name_ban_hits() {
  local root="${1:?root}"
  rg -n -e 'rusty-teams|rusty_teams' \
    --glob '!.git/**' \
    --glob '!**/target/**' \
    --glob '!**/target-*/**' \
    --glob '!**/docs/adr/**' \
    --glob '!vendor/teams-engine/NOTICE' \
    --glob '!vendor/teams-engine/README.md' \
    --glob '!**/scripts/lib/teams-engine-name-ban.sh' \
    --glob '!**/scripts/test-guardrail-banned-teams-name.sh' \
    "$root" 2>/dev/null || true
}