# 02: Hub attaches the live Org publisher

**What to build:** `TeamsOrgLibraryChat::attach_live_session` builds an `OrgPresencePublisher` from the live **Session** and the signed-in MRI and keeps it until the **Hub** takes it. `HubController::apply_org_library_chat` (called on `OrgChatAttached`) takes that publisher, reads the **Account**'s own **Presence** once, and replaces the Org placeholder **PresenceProvider** for that **Account** with a publishing one. The ADR-0027 rule in `controller/chats/hub_tray.rs` then publishes through it unchanged.

**Blocked by:** 01

**Status:** ready-for-agent

**Touches:** `crates/xbabel-teams/src/org_chat/mod.rs`, `crates/xbabel-teams/src/org_chat/org_presence_publish.rs`, `crates/xbabel-app/src/controller/chats/chat_providers.rs`, `crates/xbabel-app/src/controller/chats/tests/presence_publication.rs`

- [ ] **Hub** (`HubController::apply_org_library_chat`): an Org **ChatProvider** carrying a publisher replaces the placeholder Offline **PresenceProvider**, the tray snapshot then shows the **Presence** submenu, and its mark is the **Presence** the fake Teams transport reports for the signed-in MRI.
- [ ] **Hub** (`HubController::choose_tray_row` with `TrayMenuRow::PresenceChoice`): choosing Busy from the tray sends one `forceavailability` PUT with `Busy` through that publisher and marks Busy.
- [ ] **Hub**: a 500 answer from the fake transport leaves the previous mark and shows the existing rejection sentence naming the Org **Account**.
- [ ] An Org **ChatProvider** without a publisher (test fixtures, `awaiting_listings`) leaves the existing **PresenceProvider** untouched.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
