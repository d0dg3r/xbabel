# 08: MeetingChat in the cockpit

**What to build:** While a Jitsi **Call** runs, the meeting's chat is one **Conversation** of kind **MeetingChat** on the reserved Jitsi account. It lists under Groups like other **MeetingChat**s, opens from the cockpit, shows each message with the sender's display name, and sends what the user writes into the meeting. It is not kept after the **Call** ends.

**Blocked by:** 02

**Touches:** `crates/xbabel-jitsi/`, `crates/xbabel-app/src/controller/chats/chat_providers.rs`, `crates/xbabel-app/src/controller/chats/chat_list.rs`, `crates/xbabel-app/src/ui_call_cockpit/widgets.rs`

**Status:** done

- [x] **Provider** `xbabel-jitsi`: MUC `groupchat` bodies arrive as messages with the sender's nick; sending posts a `groupchat` message with our nick. Tested against the scripted peer.
- [x] **Hub**: during a Jitsi **Call**, the Groups list shows one **MeetingChat** for the meeting on the reserved account; after hang-up it is gone and nothing is persisted.
- [x] **Hub**: opening it from the cockpit shows the messages with sender names; sending from the **Hub** reaches the provider.
- [x] `ui_call_cockpit/widgets.rs` shows the chat entry point the **Hub** returned; `main.rs` wires it.

**Note:** The Hub keeps the **MeetingChat** in memory only (`HubController::jitsi_meeting_chat` and `live_conversation_lines`); it is listed while it is the live **Call**'s chat and is never passed to `upsert_conversation`. Sending goes through the new `CallProvider::send_meeting_chat` (default Unsupported) rather than a new `CallCommand`, so the frozen `org_call.rs` stays unchanged. `main.rs` needed no new lines: the cockpit chat composer (`send_call_chat_text`) and `poll_jitsi_call` were already wired there; the new «In Gruppen öffnen» entry is rendered and handled in `ui_call_cockpit/widgets.rs`.

## Comments

- Review fix: the cockpit's «In Gruppen öffnen» / "Open in Groups" moved from `jitsi_meeting_chat.rs` into the catalog (`jitsi_meeting_chat_open_label` in `copy_jitsi.rs`); `the_cockpit_entry_offers_to_open_the_meeting_chat_in_english` locks the English path (green before the move, which changed no wording).
