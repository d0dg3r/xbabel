# 06: Lobby on the chip, admit from the Hub

**What to build:** A **Participant** waiting in the lobby is marked on the cockpit chip, and the **Hub** can admit one or all of them through the engine's `Admit`/`AdmitAll` (audit A12, first half). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-core/src/domain.rs`, `crates/xbabel-teams/src/org_call.rs`, `crates/xbabel-teams/src/org_call/roster_tiles.rs`, `crates/xbabel-teams/src/org_call/fake_transport.rs`, `crates/xbabel-app/src/controller/call_lobby.rs`, `crates/xbabel-app/src/ui_call_cockpit/lobby_bar.rs`

**Status:** done

- [x] `xbabel-teams` mapping: an engine roster member with `in_lobby` becomes a **Participant** tile marked as waiting.
- [x] `xbabel-teams` mapping: `CallCommand::Admit` and `CallCommand::AdmitAll` map to the engine's `Admit { mri }` and `AdmitAll`.
- [x] `HubController`: the cockpit chip of a waiting **Participant** says «Wartet» (German) / «Waiting» (English) and offers «Zulassen» / «Admit», which sends `Admit` for that **Participant**; «Alle zulassen» / «Admit all» is offered while one or more wait.
- [x] `ui_call_cockpit/*.rs`: the chip and roster widget draw the controller's waiting mark and admit actions.

## Comments

Done. The engine roster's `in_lobby` members get no tile; `map_call_update` sends `CallEvent::Lobby` with them after the media surface, an empty list when nobody waits. `CallCommand::Admit { participant_id }` and `AdmitAll` map to the engine's `Admit { mri }` and `AdmitAll`. The library call hands them to `OrgCallTransport::admit`. In the **Hub**, `controller/call_lobby.rs` keeps the lobby per **Account**, clears it when the **Call** ends, and gives the cockpit «Wartet», «Zulassen» and «Alle zulassen» (English: «Waiting», «Admit», «Admit all»). The waiting people are not chips in the camera strip but a lobby bar on the media stage (`ui_call_cockpit/lobby_bar.rs`). A failed admit shows its line in the stage status. `FakeOrgCallTransport` moved to `org_call/fake_transport.rs` so `org_call.rs` stays under its ceiling. Tests: `xbabel-teams/tests/org_call_lobby.rs` RED against stubs; `controller/call_lobby_tests.rs` RED with the lobby logic removed. Link-join resolving its meeting chat (A12, second half) stays open. Not checked live: a real lobby in a Teams meeting the owner organizes.
