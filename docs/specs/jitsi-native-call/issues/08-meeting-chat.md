# 08: MeetingChat in the cockpit

**What to build:** While a Jitsi **Call** runs, the meeting's chat is one **Conversation** of kind **MeetingChat** on the reserved Jitsi account. It lists under Groups like other **MeetingChat**s, opens from the cockpit, shows each message with the sender's display name, and sends what the user writes into the meeting. It is not kept after the **Call** ends.

**Blocked by:** 02

**Touches:** `crates/xbabel-jitsi/`, `crates/xbabel-app/src/controller/chats/chat_providers.rs`, `crates/xbabel-app/src/controller/chats/chat_list.rs`, `crates/xbabel-app/src/ui_call_cockpit/widgets.rs`

**Status:** ready-for-agent

- [ ] **Provider** `xbabel-jitsi`: MUC `groupchat` bodies arrive as messages with the sender's nick; sending posts a `groupchat` message with our nick. Tested against the scripted peer.
- [ ] **Hub**: during a Jitsi **Call**, the Groups list shows one **MeetingChat** for the meeting on the reserved account; after hang-up it is gone and nothing is persisted.
- [ ] **Hub**: opening it from the cockpit shows the messages with sender names; sending from the **Hub** reaches the provider.
- [ ] `ui_call_cockpit/widgets.rs` shows the chat entry point the **Hub** returned; `main.rs` wires it.
