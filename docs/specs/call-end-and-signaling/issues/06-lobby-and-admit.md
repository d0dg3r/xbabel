# 06: Lobby on the chip, admit from the Hub

**What to build:** A **Participant** waiting in the lobby is marked on the cockpit chip, and the **Hub** can admit one or all of them through the engine's `Admit`/`AdmitAll` (audit A12, first half). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-core/src/domain.rs`, `crates/xbabel-teams/src/org_call.rs`, `crates/xbabel-teams/src/org_call/roster_tiles.rs`, `crates/xbabel-app/src/controller/`, `crates/xbabel-app/src/ui_call_cockpit/`

**Status:** ready-for-agent

- [ ] `xbabel-teams` mapping: an engine roster member with `in_lobby` becomes a **Participant** tile marked as waiting.
- [ ] `xbabel-teams` mapping: `CallCommand::Admit` and `CallCommand::AdmitAll` map to the engine's `Admit { mri }` and `AdmitAll`.
- [ ] `HubController`: the cockpit chip of a waiting **Participant** says «Wartet» (German) / «Waiting» (English) and offers «Zulassen» / «Admit», which sends `Admit` for that **Participant**; «Alle zulassen» / «Admit all» is offered while one or more wait.
- [ ] `ui_call_cockpit/*.rs`: the chip and roster widget draw the controller's waiting mark and admit actions.
