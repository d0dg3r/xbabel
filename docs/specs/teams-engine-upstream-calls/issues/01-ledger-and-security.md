# 01: Ledger and security fixes

**What to build:** A bot's adaptive card can no longer make the page send the user's Teams token, an anonymous request that carries a token in its body is refused, and buttons on cards from a bot installed for the user work. The ledger that records the whole sync exists, with every in-scope and skipped upstream commit from the spec listed. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `vendor/teams-engine/crates/session/src/session.rs`, `vendor/teams-engine/crates/session/src/request.rs`, `vendor/teams-engine/crates/session/assets/fetch.js`, `vendor/teams-engine/crates/chatsvc/src/cards.rs`, `vendor/teams-engine/crates/chatsvc/src/compose_copilot.rs`, `vendor/teams-engine/README.md`

**Status:** ready-for-agent

**Upstream commits:**

- `f337c39a` fix(cards): a bot's card can no longer receive your Teams token (GHSA-3mcx-xvjr-23qh)
- `cc4b3e57` fix(session): refuse an anonymous request that carries a body token (#853)
- `6b4678a0` fix(cards): buttons work on cards from a bot installed for you (#932)

- [ ] A ledger file in the vendor tree lists all 66 SHAs the spec names: the 61 in-scope commits as `pending`, the four out-of-scope ones as `skipped` with «out of scope, own spec», `cbff89cc` as the snapshot base. The vendor README points to it. One row per commit, so later tickets edit only their own rows (the ledger is therefore not in any ticket's Touches).
- [ ] **Provider** `session`: the token placeholder test from `f337c39a` (a second placeholder copy is refused before any token is fetched) passes in our tree.
- [ ] **Provider** `session`: the anonymous-request-with-body-token test from `cc4b3e57` passes in our tree.
- [ ] Every upstream commit listed here is in the tree as one cherry-pick with paths under `vendor/teams-engine`, the upstream subject kept and an `Upstream: <sha>` trailer; its own tests run and pass in our tree (**Provider** seam: the `calling` / `session` / `chatsvc` crate tests).
- [ ] Each listed commit's ledger row says `taken`, `adapted` (what changed) or `skipped` (why).
- [ ] Our local engine behaviour stays green: ScreenViewer modalities, screen line stays one line, Personal signalling, ring and cancel, Transcript tap.
- [ ] `./scripts/quality-gate.sh` and `./scripts/check-agent-guardrails.sh` green.
