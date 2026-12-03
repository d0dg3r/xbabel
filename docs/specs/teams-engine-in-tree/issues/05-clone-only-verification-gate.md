# 05: Clone-only verification gate

**What to build:** End-to-end DoD for self-containment: on a tree with no sibling checkout, Guardrails and the quality gate are green; CI or scripts no longer assume a neighbour repo for the Teams **Provider**. This closes ADR-0021’s clone-only promise after wiring (02) and scrub (04).

**Blocked by:** 02 (Workspace resolves in-tree only), 04 (Scrub living tree and guardrail ban)

**Status:** done

- [x] Provider / workspace: With the sibling path absent, Guardrails and `./scripts/quality-gate.sh` (or the three cargo commands it wraps) succeed.
- [x] Docs / scripts: No living CI or agent instruction still requires placing an external Teams library checkout beside xbabel to build the **Provider**.
- [x] Headless gate evidence at the workspace–build seam each checkbox names (`crates/xbabel-teams/tests/teams_engine_vendor_tree.rs`).
