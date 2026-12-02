# 03: Live Org Realtime Chat & Unblocked In-Call Messaging

**What to build:** Org **Conversation** messages, typing hints, and **Presence** updates stream live into the **Hub** during and outside a **Call**, and users can send messages while in an active **Call** with unread badges updating cleanly when the `Chat` widget is collapsed.

**Blocked by:** 01: Live Teams Sessions, Tokio Runtime Bridge & Persistent Sign-In

**Status:** ready-for-agent

- [ ] Provider (`xbabel-teams`): Org chat realtime runs on a dedicated `chatsvc::Realtime` instance (distinct `InstanceNames` separate from `CallEngine`) and forwards live `MessageEvent`, `TypingEvent`, and `PresenceUpdate` events.
- [ ] Hub (`HubController`): Sending a message in any **Conversation** (including the active **Call**'s 1:1 **Conversation**) succeeds while `SessionUse::InCall` (no longer blocked).
- [ ] Hub (`HubController`): Incoming live `MessageEvent`s append to the matching **Conversation**, increment the unread count on the **Call** `Chat` toggle while the `Chat` widget is collapsed, and clear the unread count when expanded.
- [ ] Headless test at the `xbabel-teams` Provider seam and the `HubController` seam.
