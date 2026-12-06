# 02: Three ways to place a Call

**What to build:** Placing a **Call** from an open **Conversation** stays unavailable when that **Account** is busy, when its **Session** is not the Teams client, when a Teams Org **Conversation** is not a Direct or a Group, or when a Teams Personal **Conversation** is not a Direct whose audio path is ready. A **Person** path still offers audio for Teams Org or Teams Personal, and video for Teams Org or a Teams Personal **Account** whose audio path is ready. The dial field still places only when that **Account** has a live call provider and its **Session** is the Teams client. The person card, the dial field, the cockpit, and the people search place, answer, reject, and hang up through that one **Call**.

**Blocked by:** 01 — One Call end.

**Touches:** `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/controller/dial.rs`, `crates/xbabel-app/src/controller/people.rs`, `crates/xbabel-app/src/controller/call_cockpit.rs`, `crates/xbabel-app/src/controller/mod.rs`

**Status:** ready-for-agent

- [ ] The **Call** keeps three place checks. The **Conversation** check, the **Person**-path check, and the dial-field check do not collapse into one.
- [ ] The **Hub** person card, dial field, cockpit, and people search place, answer, reject, and hang up through the **Call** module.
- [ ] Headless test on the **Call** module for the three checks, and on `HubController` for the four callers. No window.
