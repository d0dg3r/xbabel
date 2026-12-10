# 04: MeetingStage, sign-in window, Settings and Chats restart Teams without freezing

**What to build:** The remaining restarts begin in the background and return at once: a **MeetingStage** borrowing a Teams **Account**'s window and giving it back, opening the sign-in window and the windowless restart after sign-in, and opening the Teams window from Settings and from Chats. Each one's follow-up (window state, notice, refresh) runs when the start is taken. With no caller left, the synchronous restart in the **HubController** is removed (contract).

**Blocked by:** 03

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/controller/teams_session_start.rs`, `crates/xbabel-app/src/controller/session_lifecycle.rs`

- [ ] `HubController` test: joining a Teams meeting that borrows the **Account**'s window returns with readiness held; after release and a tick the **MeetingStage** shows the borrowed window; leaving it restores the earlier window state the same way.
- [ ] `HubController` test: opening the sign-in window returns with readiness held and shows the window after take; the windowless restart after sign-in also returns at once.
- [ ] `HubController` test: opening the Teams window from Settings and from Chats returns with readiness held and shows it after take.
- [ ] No synchronous restart of a Teams **Session** remains in the **HubController** (the old restart function is gone).
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
