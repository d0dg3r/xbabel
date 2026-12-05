# 05: Jumps to the owning icon

**What to build:** People search stays on Chats and on **Calls**, and is absent on Groups and Channels. A **DirectoryPerson** opens the Direct and activates Chats. When that **Conversation** is the active **Call**, the **Hub** stays on **Calls** and opens the in-call chat panel. Accepting a chat **DraftProposal** opens the **Conversation** on the icon that owns its kind. Accepting a calendar **DraftProposal** still opens the event editor.

**Blocked by:** 02 — Channels icon

**Touches:** `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/controller/drafts.rs`, `crates/xbabel-app/src/controller/people.rs`

**Status:** done

- [x] The **Hub** offers people search on Chats and on **Calls**, and not on Groups or Channels.
- [x] Opening a **DirectoryPerson** activates Chats and that Direct. When the **Conversation** is the active **Call**, the **Hub** stays on **Calls** and opens the in-call chat panel.
- [x] Accepting a chat **DraftProposal** opens its **Conversation** on Chats or Groups according to kind. Accepting a calendar **DraftProposal** still opens the event editor.
- [x] Headless test on `HubController`. No window.
