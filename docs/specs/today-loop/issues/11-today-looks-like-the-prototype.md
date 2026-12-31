# 11: Today looks like the prototype it was chosen from

**What to build:** The owner compared the shipped **Today** with prototype `spikes/today-loop` variant **C Begleiter** and asked for the look of the prototype (2026-12-31). **Today** uses the whole width of the workspace. A section has a quiet heading and no box around it. A reply-needed row takes at most three lines: title with its marks, latest line, **Account**. Join sits under the event title.

**Blocked by:** 03 Today first glance is the companion layout

**Touches:** `crates/xbabel-app/src/ui_calendar/today.rs`, `crates/xbabel-app/src/ui_calendar/today_reply_rows.rs`, `crates/xbabel-app/src/ui_calendar/today_slot.rs`, `crates/xbabel-app/src/ui_calendar/today_news.rs`, `crates/xbabel-app/src/ui_calendar/today_reminders.rs`, `crates/xbabel-app/src/surface/today.rs`, `crates/xbabel-app/src/surface/settings.rs`, `crates/xbabel-app/src/controller/today.rs`, `crates/xbabel-app/src/controller/catalog_calendar.rs`, `crates/xbabel-app/src/controller/screenshot_fixture/mod.rs`

**Status:** done

- [x] **Hub**: **Today** fills the workspace width; **Settings** cards keep their 1080 px measure.
- [x] **Hub**: agenda, reply-needed rows, Quick Links, News and the companion have a quiet heading and no panel around the section.
- [x] **Hub**: the reply-needed list is headed «Braucht eine Antwort» / «Needs a reply».
- [x] **Hub**: a reply-needed row is title with kind mark, latest line, and one line with **Account** and, for a Direct, the email of the **Participant**; the **Context** is a coloured mark at the right edge. The row has no frame, only a hover colour.
- [x] **Hub**: an empty section is one quiet line.
- [x] **Hub**: Join on the interrupt band sits under the event title.
- [x] The README pictures and the title picture show the new look.

## Comments

- 2026-12-31: Two things of the prototype stay out. The time of the latest message: no list row carries it today. Separate marks «mention» and «reply»: a **Provider** reports both as one flag ([today-mentions](../../today-mentions/spec.md)). The avatar and the unread count stay, although the prototype has neither.
- 2026-12-31: Compared picture by picture with variant C. The new dev-fixture screen state `today-stream` shows the stream beside the companion; until now no picture did. In the 300 px companion the **Context** mark sits on the **Account** line, so the name keeps the title line.
