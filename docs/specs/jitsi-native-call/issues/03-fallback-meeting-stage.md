# 03: Fallback to the MeetingStage with a notice

**What to build:** When a native join is not possible, the **Hub** opens the same meeting URL in the **MeetingStage** and shows a one-line notice with the reason. The **Provider** classifies refusals from the wire and reports them as a `CallEvent`. Lobby, E2EE (detected from a **Participant**'s presence, also after the **Call** connected), a hard client-requirements reject, sign-in required, visitor redirect, and «unavailable» (not Jitsi, transport failure, session ended before media) fall back. `PasswordRequired` and `WaitingForHost` are classified here but handled in 04 (until then they fall back too).

**Blocked by:** 02

**Touches:** `crates/xbabel-jitsi/`, `crates/xbabel-core/src/domain.rs`, `crates/xbabel-app/src/controller/stage.rs`, `crates/xbabel-app/src/controller/chats/call_media.rs`, `crates/xbabel-app/src/ui_stage.rs`

**Status:** ready-for-agent

- [ ] **Provider** `xbabel-jitsi`: a pure classifier maps each captured stanza to its outcome. The cases are MUC `not-authorized` → `PasswordRequired`; `registration-required` with `<lobbyroom>` → `Lobby`; `registration-required` with `<waiting-for-host/>` → `WaitingForHost`; `<client-requirements action="reject">` with a hard missing feature → `ClientRefused` (with the feature names); a conference-request `not-authorized` or `authentication=true` → `SignInRequired`; a `vnode` → `Unsupported`; a **Participant** presence with `jitsi_participant_e2ee.enabled=true` or the feature `https://jitsi.org/meet/e2ee` → `E2ee`.
- [ ] **Hub**: each fallback outcome ends the native **Call** (no live **Call** remains) and opens the **MeetingStage** for the same URL through `open_stage_in_context`. Tested headless with a fake provider emitting each outcome and `FakeStage`.
- [ ] **Hub**: the notice names the reason in one line, bilingual from the Hub catalog (for example «Lobby: Meeting in der MeetingStage geöffnet.»). `ui_stage.rs` shows the notice the **Hub** returned, and `main.rs` renders it.
- [ ] **Hub**: an E2EE presence that arrives after the **Call** connected also falls back.
- [ ] **Hub**: when the **MeetingStage** itself fails to open, the error is shown and the **MeetingStage** stays inactive (as `join_event_meeting_surfaces_stage_error_and_keeps_stage_inactive`).
