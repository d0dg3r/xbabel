# 04: Open a Today reply into the focused stream

**What to build:** A click on a reply-needed row marks it read and opens a focused stream with the composer. The browse list does not sit beside that stream. A compact **Today** companion stays beside the stream and shows the interrupt and the remaining reply-needed rows. Esc returns to **Today**. After a send the stream stays open.

**Blocked by:** 03 Today first glance is the companion layout

**Touches:** `crates/xbabel-app/src/controller/today.rs`, `crates/xbabel-app/src/controller/chats/open_conversation.rs`, `crates/xbabel-app/src/ui_calendar/today.rs`, `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `crates/xbabel-app/src/ui_calendar/chat_list_column.rs`, `crates/xbabel-app/src/ui_calendar/center.rs`, `crates/xbabel-app/src/main.rs`

**Status:** ready-for-agent

Prototype state the **Hub** model must express (`spikes/today-loop`):

```
surface: today | stream | browse
streamFrom: today | browse
companion: only when surface=stream and streamFrom=today
```

- [ ] **Hub**: a click on a reply-needed row marks it read through the existing mark-read path.
- [ ] **Hub**: that click opens the existing stream and composer, keeps the section on the **Today** loop, and does not switch to Chats, Groups, or Channels.
- [ ] **Hub**: the composer names the **Account** and **Provider** («Antworten als»).
- [ ] **Hub**: the browse list does not sit beside a stream opened from **Today**.
- [ ] **Hub**: the companion is visible only when the stream was opened from **Today**. It shows the interrupt band and the remaining reply-needed rows. It is not a Chats, Groups, or Channels list.
- [ ] **Hub**: a click on another companion reply row opens that stream.
- [ ] **Hub**: a row that no longer needs a reply leaves **Today** and the companion.
- [ ] **Hub**: the stream inspector stays closed until `Ctrl+.`.
- [ ] **Hub**: after a send the stream stays open.
- [ ] **Hub**: Esc from a stream opened on **Today** returns to **Today**. Esc leaves the **Command Palette** alone while it is open.
- [ ] Shell tests name the Today view, the stream view, the companion beside the stream, and `main.rs` for Esc and `Ctrl+.`.
- [ ] Headless test at the seam each checkbox names.
