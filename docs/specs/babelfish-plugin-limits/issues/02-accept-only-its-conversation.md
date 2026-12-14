# 02: Accepting a chat draft prefills only its own Conversation

**What to build:** `accept_draft` prefills the composer only after its **Conversation** opened. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/controller/drafts.rs`

**Status:** done

- [x] `HubController::accept_draft`: a `ChatReply` whose **Conversation** cannot open returns an error, leaves the composer empty and keeps the **DraftProposal**.

## Comments

- 2026-12-14: RED: a draft for an unknown Conversation was prefilled into the open one. GREEN: `accept_draft` opens first, then prefills; `drafts_conversation_missing` has German and English copy. The old `accept_chat_reply_draft_prefills_composer_only` used a Conversation that did not exist, so its checks moved into the new positive test.
