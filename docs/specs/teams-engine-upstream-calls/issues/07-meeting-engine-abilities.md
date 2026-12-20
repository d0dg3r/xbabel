# 07: Meeting engine abilities

**What to build:** The engine joins a channel meeting to the chat message it is anchored to, knows when a presenter is asked to admit people waiting in the lobby and reports a refused «Admit all» once, knows the recording consent state when joining a meeting that already requires it, and keeps call statistics (audio codec, bitrate, loss, dropouts). The Teams Org **Provider** builds with the new meeting target (it passes no message id until the **Hub** has one). The **Hub** surface for these abilities is a follow-up spec. See [spec](../spec.md).

**Blocked by:** 06

**Touches:** `vendor/teams-engine/crates/calling/src/meeting.rs`, `vendor/teams-engine/crates/calling/src/meeting_options.rs`, `vendor/teams-engine/crates/calling/src/join.rs`, `vendor/teams-engine/crates/calling/src/organizer.rs`, `vendor/teams-engine/crates/calling/src/roster.rs`, `vendor/teams-engine/crates/calling/src/diagnostics.rs`, `vendor/teams-engine/crates/calling/src/signaling.rs`, `vendor/teams-engine/crates/calling/src/trouter_events.rs`, `vendor/teams-engine/crates/calling/src/whiteboard.rs`, `vendor/teams-engine/crates/calling/src/breakout.rs`, `vendor/teams-engine/crates/calling/src/call/stats.rs`, `vendor/teams-engine/crates/calling/src/call/teardown.rs`, `vendor/teams-engine/crates/calling/src/call/bots.rs`, `vendor/teams-engine/crates/calling/src/call/audio_switch.rs`, `vendor/teams-engine/crates/calling/src/call/setup.rs`, `vendor/teams-engine/crates/calling/src/call/signaling_loop.rs`, `vendor/teams-engine/crates/calling/src/call/commands.rs`, `vendor/teams-engine/crates/calling/src/call/media_ticks.rs`, `vendor/teams-engine/crates/calling/src/call/mod.rs`, `crates/xbabel-teams/src/org_call.rs`

**Status:** done

**Upstream commits:**

- `692e081a` fix(calling): a channel meeting joins the chat message it is anchored to (#463)
- `7c4278df` fix(calls): presenters are asked to admit people waiting in the lobby (#455)
- `fd828a3c` fix(calls): a refused "Admit all" says so once, not "admit failed" per guest (#457)
- `00a05690` fix(calls): the recording consent prompt shows when you join a meeting that already requires it (#650)
- `c729e88a` feat(calls): call report shows the audio codec, bitrate, loss and dropouts (#907)

- [x] Teams Org **Provider**: joining a meeting from a **Conversation** still passes the same meeting target as before plus no message id; red test first for the new field at the Teams **Provider** seam.
- [x] Our lobby «Zulassen» at the call chip (call-end-and-signaling) stays green.
- [x] The spec's follow-up list (presenter lobby prompt, recording consent prompt, call report, channel meeting anchoring in the **Hub**) is written into the spec's Further Notes with the engine ability each one uses.
- [x] Every upstream commit listed here is in the tree as one cherry-pick with paths under `vendor/teams-engine`, the upstream subject kept and an `Upstream: <sha>` trailer; its own tests run and pass in our tree (**Provider** seam: the `calling` / `session` / `chatsvc` crate tests).
- [x] Each listed commit's ledger row says `taken`, `adapted` (what changed) or `skipped` (why).
- [x] Our local engine behaviour stays green: ScreenViewer modalities, screen line stays one line, Personal signalling, ring and cancel, Transcript tap.
- [x] `./scripts/quality-gate.sh` and `./scripts/check-agent-guardrails.sh` green.

## Comments

- 5 upstream commits in ticket order, each one commit with its upstream subject, author and an `Upstream:` trailer. `IMPORT_SHA` stays `cbff89cc`.
- `692e081a` `adapted`: calling part applied. app-call-model, app-state, app and core are not vendored. Recovery drive test builds `MeetingTarget` with `message_id: None`. Teams Org **Provider** mapping moved to `org_call/calling_spec.rs`; joining from a **Conversation** still passes no message id. Red test first: `joining_a_meeting_from_a_conversation_passes_no_message_id`.
- `7c4278df` `adapted`: calling part applied. app-call-model and app-state are not vendored. `roster.rs` keeps our diagnostic summary without `role=`. Classify test red first. Lobby «Zulassen» stayed green.
- `fd828a3c` `taken`: applied clean; admit-all notice test red first. Lobby «Zulassen» stayed green.
- `00a05690` `adapted`: applied onto our camera-preview path. Meeting-state join test red first.
- `c729e88a` `adapted`: calling part applied. app-call-model is not vendored. SDP golden wrap from ticket 06 stays.
- After every pick the ScreenViewer / ScreenSharer modality tests, the screen-line-stays-one-line test, Personal signalling, ring and cancel, and the Transcript tap stayed green.
- Follow-up **Hub** work is listed in the spec Further Notes with the engine ability each one uses. No new **Hub** UI.
- `./scripts/quality-gate.sh` and `./scripts/check-agent-guardrails.sh` green. Integration tip stayed `8f9463a59`.
