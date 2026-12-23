# 01: A second sign-in click keeps the sign-in window

**What to build:** A click on the start control in Chats, Calls, or Settings while the Microsoft sign-in is open brings that window to the front. Today it stops the browser and starts it again, and a half-finished sign-in is lost.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller/session_lifecycle.rs`, `crates/xbabel-app/src/controller/teams_session_start.rs`, `crates/xbabel-teams/src/session.rs`, `crates/xbabel-teams/src/session/start.rs`

**Status:** done

**Upstream:** `a0f8ffd5`

- [x] **Hub**: after a probe reported that sign-in is needed and the visible window is up, the Chats and Calls start control starts no second browser (the recording spawner still counts one visible start).
- [x] **Hub**: the same holds while the visible start is still pending.
- [x] **Hub**: «open window» in Settings on such an **Account** starts no second browser either, and the window then stays open after a connected probe, as a Settings window does today.
- [x] **Hub**: a **Session** that is down still starts with a visible window from the start control.
- [x] **Hub**: a **Session** that runs without a window still restarts with one from Settings.
- [x] **Hub**: another **Account**'s **Session** stays untouched.
- [x] Teams **Provider** (`xbabel-teams`): the kept **Session** asks its page to come to the front. A refusal is no error for the user.
- [x] Headless test at the seam each checkbox names.

## Comments

- Found while building: after a click on a **Session** that was down, the next probe started the same window again as soon as it saw the sign-in page, under the typing user. The probe now keeps that window too. Only a missing Teams tab still starts a new browser.
- During a **Call** or a borrowed **MeetingStage** the Settings control now also keeps the window instead of ending the meeting.
- `session_lifecycle.rs` is at 1180 lines. New code goes into `teams_session_start.rs` or a new sibling.
- Whether the compositor lets the window raise itself is checked in ticket 15.
- Review: a kept window has no new start, so the chats connect again once the probe sees the finished sign-in. A click after the user closed the window opens a new one at once. A borrowed **MeetingStage** keeps its window when a sign-in becomes necessary.
- A window stuck on a dead page is no longer restarted by a click. «Stop» in Settings and opening again does it.
- Open: if Microsoft signs in through a popup, the Teams page may come to the front instead of it. Not seen; ticket 15 checks it.
