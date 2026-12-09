# 15: Status errors as one localized sentence

**What to build:** Chats, Groups, **Channels**, **Calls**, and the **Call** cockpit show `shown_status_error()` in red above their content. Today that is the raw **Provider** or browser text: English sentences in a German **Hub** («no open Teams or Outlook tab in the browser», «no fresh token for https://graph.microsoft.com/User.Read») or a multi-line JavaScript `SecurityError` in an English **Hub**. The screen shows one localized sentence per failure kind instead: a failed directory search and a failed inbox load each get their own sentence in German and English that names the **Provider** in plain words and says what still works. The raw text goes to the log only, never on screen. Found by the screenshot sweep after tickets 01–11; it blocks ticket 14's «no sentence in the wrong **InterfaceLanguage**» check.

**Blocked by:** None (start after the review-fix branch is merged: it touches `chat_list_column.rs` and `calls.rs`)

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/controller/chats/chat_list.rs`, a catalog sibling under `crates/xbabel-app/src/controller/interface_language/`, `crates/xbabel-app/src/ui_calendar/chat_list_column.rs`, `crates/xbabel-app/src/ui_calendar/calls.rs`, `crates/xbabel-app/src/ui_call_cockpit/widgets.rs`

- [ ] **Hub** (status sentence): with a directory-search error or an inbox error set from a raw **Provider** text, `shown_status_error()` yields a localized sentence in German and in English; the raw text never appears in it.
- [ ] **Hub** (precedence): a directory-search failure still shows ahead of an inbox failure, as today.
- [ ] The raw error text is logged once per change, not on every frame.
- [ ] `chat_list_column.rs`, `calls.rs`, and `ui_call_cockpit/widgets.rs` render the Hub sentence (shell test in the repo's source-scan style).
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
