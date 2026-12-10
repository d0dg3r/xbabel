# 05: The windowless Personal page does not read new messages for the user

**What to build:** Bug from a live check on 2026-12-10. The user sent a message from the phone account (joe@example.net) to the Personal 1:1 that Teams keeps hidden. The **Conversation** came back in the **Hub** list, as ticket 07 of `conversation-list-web-parity` requires for a hidden chat with an unread message. Then the message turned read without the user reading it, and the **Conversation** left the list again. Cause, checked on the live page (labels and booleans only):
- The windowless Personal page had exactly that 1:1 open: its `chat-header-<19: id>` was shown. It opens there when a placed **Call** (ticket 04) presses the call button, and Teams also reopens the last opened chat when the page loads.
- The headless page reports `document.visibilityState` `visible` and `document.hasFocus()` true. So Teams web treats each new message in the open chat as seen and marks it read.
- A hidden chat with no unread message is not listed (ticket 07, the same as Teams web), so the **Conversation** left the list again. The page's own chat list no longer showed it either.

The page must never hold a real **Conversation** open while no **Call** runs on it. After a **Session** starts and after a **Call** on the page ends, the page parks on the self chat «Notes» (`48:notes`, the treeitem whose `data-fui-tree-item-value` ends with `|48:notes`). That chat has no other **Participant**, so nothing in it can be read for the user. See [spec](../spec.md).

**Blocked by:** 04

**Touches:** `crates/xbabel-teams/src/personal_call.rs`, `crates/xbabel-app/src/controller/session_lifecycle.rs`, `crates/xbabel-app/src/controller/chats/tests/personal_call_rings.rs`, `crates/xbabel-teams/tests/personal_live_signalling.rs`

**Status:** ready-for-agent

- [ ] Provider: a park page script clicks the «Notes» treeitem when a `chat-header-<19: id>` of another chat is shown. It does nothing if no chat is open, or if «Notes» is already open. If «Notes» is not listed, it reports that and changes nothing. It is bounded and only reads and clicks DOM (no cookies, tokens or storage).
- [ ] Hub: when a placed or answered Personal **Call** ends (hang-up in the **Hub**, or the page controls disappear), the **Hub** asks the Personal transport to park the page. Tested on `HubController` with the recording page.
- [ ] Hub: when a Personal **Session** attaches (where `start_personal_calling_trouter` runs), the page is parked once. A failed park is logged and does not fail the attach.
- [ ] **Manual:** after a Personal **Call** placed from xbabel ends, the phone account sends a message to that 1:1. The **Conversation** appears in the **Hub** list with the message unread and stays there until the user opens it in xbabel. The result is noted under `## Comments`.

## Comments
