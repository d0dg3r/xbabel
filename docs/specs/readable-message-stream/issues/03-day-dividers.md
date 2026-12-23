# 03: Day dividers

**What to build:** The stream shows a divider where a new local day starts: «Heute», «Gestern», then the date.

**Blocked by:** 02 Time and five-minute groups for Teams and Slack

**Touches:** `crates/xbabel-app/src/controller/stream.rs`, `crates/xbabel-app/src/ui_calendar/chat_thread.rs`, `crates/xbabel-app/src/controller/interface_language/`

**Status:** done

- [x] **Hub**: a divider precedes the first message of each local day, including the oldest loaded one.
- [x] **Hub**: labels are «Heute» and «Gestern» (German) or «Today» and «Yesterday» (English); older days show a date in the active **InterfaceLanguage**, with the year when it is not the current one.
- [x] **Hub**: two messages around local midnight fall under different dividers, and the second starts a new group even within five minutes.
- [x] **Hub**: after midnight the labels move on without reopening the **Conversation**.
- [x] **Hub**: loading older Teams messages keeps one divider per day.
- [x] **Hub**: lines without a time create no divider.
- [x] **Hub** UI: the stream file paints the prepared divider.
- [x] Headless test at the seam each checkbox names.
