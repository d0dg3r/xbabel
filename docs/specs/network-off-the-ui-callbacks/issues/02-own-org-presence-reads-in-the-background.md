# 02: The own Org Presence is read in the background

**What to build:** When the Org **Conversation** list attaches with a presence publisher, the Org **Presence** **Provider** attaches at once with an unknown own **Presence**. The read of the signed-in user's own **Presence** starts in the background (begin / pending / take, as in [network-off-the-hub-tick](../../network-off-the-hub-tick/spec.md)) and the **Hub** takes it on a later tick.

**Blocked by:** none

**Touches:** `crates/xbabel-teams/src/org_presence.rs`, `crates/xbabel-app/src/controller/chats/chat_providers.rs`, `crates/xbabel-app/src/hub_tick.rs`, `crates/xbabel-app/src/controller/chats/tests/`

**Status:** ready-for-agent

- [ ] **Hub**: with a fake `CardTransport` that holds the own **Presence** read, the `OrgChatAttached` live event returns without waiting and the Org list is attached.
- [ ] **Hub**: once the read lands, a later tick shows the own Org **Presence** in the tray.
- [ ] **Hub**: a failed read leaves the own **Presence** unknown and does not detach the **Provider**.
- [ ] `attach_publishing_org_presence` no longer calls `refresh_own_presence` synchronously.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
