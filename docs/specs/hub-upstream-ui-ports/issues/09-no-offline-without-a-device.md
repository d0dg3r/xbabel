# 09: No Offline mark for a person without a device

**What to build:** A person for whom Teams reports «Offline» without any device shows no **Presence** mark. A real «Offline» stays.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-teams/src/org_presence.rs`, `crates/xbabel-teams/src/org_chat/mod.rs`, `crates/xbabel-teams/src/personal_chat.rs`, `crates/xbabel-teams/src/personal_chat/presence.rs`, `crates/xbabel-core/src/contracts.rs`, `crates/xbabel-app/src/controller/chats/conversation_actions.rs`, `crates/xbabel-app/src/controller/chats/directory.rs`, `vendor/teams-engine/crates/chatsvc/src/presence.rs`, `docs/specs/teams-personal-presence-and-read/spec.md`

**Status:** ready-for-agent

**Upstream:** `d9e31026`

- [ ] Teams **Provider** (`xbabel-teams`), Org lookup: «Offline» without a device type is unknown; with one it is Offline.
- [ ] Teams **Provider**, Org push: the same rule, once the engine passes the device type on. If the push does not carry the field, a push without it never turns a known Offline into unknown; the finding goes under Comments.
- [ ] Teams **Provider**, Personal: the same rule. A value the **Hub** does not know is unknown, no longer Offline.
- [ ] Every other **Presence**, including InCall and Away with «out of office», ignores the device type.
- [ ] **Hub**: an unknown reading shows no dot and no label in the list, the header, and the inspector.
- [ ] **Hub**: an unknown reading after Available removes the old mark.
- [ ] **Hub**: a failed lookup removes nothing.
- [ ] **Hub**: the own **Account**'s **Presence** is unchanged.
- [ ] The decision «unknown values to Offline» in teams-personal-presence-and-read is amended with a link to this ticket.
- [ ] A changed vendor file has its row in the ledger.
- [ ] Headless test at the seam each checkbox names.
