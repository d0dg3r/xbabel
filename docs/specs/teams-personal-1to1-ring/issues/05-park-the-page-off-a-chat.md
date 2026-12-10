# 05: The windowless Personal page does not read new messages for the user

**What to build:** Bug from a live check on 2026-12-10. The user sent a message from the phone account (joe@example.net) to the Personal 1:1 that Teams keeps hidden. The **Conversation** came back in the **Hub** list, as ticket 07 of `conversation-list-web-parity` requires for a hidden chat with an unread message. Then the message turned read without the user reading it, and the **Conversation** left the list again. Cause, checked on the live page (labels and booleans only):
- The windowless Personal page had exactly that 1:1 open: its `chat-header-<19: id>` was shown. It opens there when a placed **Call** (ticket 04) presses the call button, and Teams also reopens the last opened chat when the page loads.
- The headless page reports `document.visibilityState` `visible` and `document.hasFocus()` true. So Teams web treats each new message in the open chat as seen and marks it read.
- A hidden chat with no unread message is not listed (ticket 07, the same as Teams web), so the **Conversation** left the list again. The page's own chat list no longer showed it either.

The page must never hold a real **Conversation** open while no **Call** runs on it. After a **Session** starts and after a **Call** on the page ends, the page parks on the self chat «Notes» (`48:notes`, the treeitem whose `data-fui-tree-item-value` ends with `|48:notes`). That chat has no other **Participant**, so nothing in it can be read for the user. See [spec](../spec.md).

**Blocked by:** 04

**Touches:** `crates/xbabel-teams/src/personal_call.rs`, `crates/xbabel-app/src/controller/session_lifecycle.rs`, `crates/xbabel-app/src/controller/chats/tests/personal_call_rings.rs`, `crates/xbabel-teams/tests/personal_live_signalling.rs`

**Status:** ready-for-human

- [x] Provider: a park page script clicks the «Notes» treeitem when a `chat-header-<19: id>` of another chat is shown. It does nothing if no chat is open, or if «Notes» is already open. If «Notes» is not listed, it reports that and changes nothing. It is bounded and only reads and clicks DOM (no cookies, tokens or storage).
- [x] Hub: when a placed or answered Personal **Call** ends (hang-up in the **Hub**, or the page controls disappear), the **Hub** asks the Personal transport to park the page. Tested on `HubController` with the recording page.
- [x] Hub: when a Personal **Session** attaches (where `start_personal_calling_trouter` runs), the page is parked once. A failed park is logged and does not fail the attach.
- [ ] **Manual:** after a Personal **Call** placed from xbabel ends, the phone account sends a message to that 1:1. The **Conversation** appears in the **Hub** list with the message unread and stays there until the user opens it in xbabel. The result is noted under `## Comments`.

## Comments

- 2026-12-10 (agent, `feat/call-tones-personal`): Implemented. `park_personal_page` runs `PERSONAL_PARK_PAGE_JS` on the Personal page: if a `chat-header-<id>` shows and it is not `chat-header-48:notes`, it clicks the treeitem whose `data-fui-tree-item-value` ends with `|48:notes`. No chat open or «Notes» open: nothing. «Notes» not listed: the error «Personal page does not list «Notes», so it stays on its chat», and no click. One look, at most one click, no waits; the script reads and clicks DOM only. `LivePersonalCallTransport` parks through `PersonalPageExchange::park_off_chat` after it presses Hang up, and when its call-controls read sees the page **Call** end. The live page spawns the park on the runtime and returns at once, so the **Hub** tick never waits; a failed park does not fail the hang-up. On Personal **Session** attach the park runs once in the same background task as `start_personal_calling_trouter`, after it; a failure is logged as a Warn **DiagnosticEvent** (subsystem `calling`, code `personal_page_park_failed`) and the attach stays Connected.
  - Red before green: `parking_the_page_clicks_the_notes_chat_when_another_chat_is_open` (E0432, no `park_personal_page`); `a_page_that_does_not_list_notes_reports_that_it_stays_on_its_chat` (panicked at `expect_err`: the park returned Ok); `hanging_up_a_placed_personal_call_parks_the_page_on_notes` (E0407, no `park_off_chat` on `PersonalPageExchange`); `an_answered_personal_call_the_page_ends_parks_the_page_on_notes` (panicked: no `page:park` after the page ended the **Call**); `attaching_a_personal_session_parks_its_page_once_and_a_failed_park_keeps_the_session` (left 0 parks, right 1).
  - Open: the attach park runs once, right after the Trouter start. If Teams reopens the last chat only after that moment, no `chat-header-…` shows yet and the park does nothing. The manual check shows whether that happens.
