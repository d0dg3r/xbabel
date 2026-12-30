# 03: Today first glance is the companion layout

**What to build:** The first glance on **Today** is the interrupt band, then the local day's agenda as a film, then the reply-needed list. **NewsItem**s, Quick Links, and the **DraftProposal** line stay below that glance. A click on an agenda item shows the existing inspector on **Today**; the reply-needed list stays. Join from the interrupt or the inspector keeps the user on **Today**.

**Blocked by:** 02 Reply-needed list on Today

**Touches:** `crates/xbabel-app/src/controller/today.rs`, `crates/xbabel-app/src/ui_calendar/today.rs`, `crates/xbabel-app/src/ui_calendar/today_slot.rs`, `crates/xbabel-app/src/ui_calendar/inspector.rs`, `crates/xbabel-app/src/surface/today.rs`

**Status:** ready-for-agent

**Today** today shows: day title, date label, agenda summary chip, unread summary chip, `+ Event`, interrupt slot, agenda heading and count, agenda rows, empty agenda, inspector with «Zur Agenda», RSVP and Join, unread heading and count, unread rows, unread empty state, «Alle Chats», **DraftProposal** preview, Quick Links, and News.

- [ ] **Hub**: the first glance shows a live **Call** or **MeetingStage**, the next joinable **UnifiedEvent**, the day's agenda film, and the reply-needed rows.
- [ ] **Hub**: interrupt priority stays **Call**, else **MeetingStage**, else today's next joinable **UnifiedEvent**, else empty.
- [ ] **Hub**: a live **Call** or **MeetingStage** stays on the interrupt band when its **Account** is outside the active **Context**.
- [ ] **Hub**: Join from the interrupt band stays on **Today**.
- [ ] **Hub**: the agenda film lists every **UnifiedEvent** of the local calendar day. All-day events come first, then timed ones by start, then title. Past events stay. An empty film stays and says the day is free.
- [ ] **Hub**: the agenda film shows the start already stored on the **UnifiedEvent** and the color already stored on its **CalendarSource**. The headless test reads those stored values.
- [ ] **Hub**: a click on an agenda film item selects that **UnifiedEvent** and shows the existing inspector on **Today**. The reply-needed list stays put.
- [ ] **Hub**: «Zur Agenda» and Esc clear the event selection and show the film again. Esc leaves the **Command Palette** alone while it is open. Join from that inspector stays on **Today**. Leaving **Today**, or a **Context** change that hides the selected **UnifiedEvent**, clears the selection.
- [ ] **Hub**: **Person** stays off the first glance. **NewsItem**s and Quick Links stay on **Today** below the first glance. A **DraftProposal** stays as a compact line below the first glance. `+ Event` opens the same editor as Calendar; **Today** grows no editor of its own.
- [ ] Split of **Today**: day title stays; date label stays; agenda summary chip stays; unread summary chip stays and counts reply-needed rows; `+ Event` stays; interrupt slot stays as the interrupt band; agenda heading, count, and rows stay as the film; empty agenda stays; inspector, «Zur Agenda», RSVP, and Join stay; unread heading, count, rows, and empty state move into the reply-needed list on the first-glance stack; «Alle Chats» leaves; **DraftProposal** preview, Quick Links, and News stay below the first glance.
- [ ] **Hub**: **Today** content fills the available width and is capped by the Today content measure token.
- [ ] Shell tests name the Today view, the interrupt slot, the agenda inspector, and `main.rs` where a visible control is painted.
- [ ] Headless test at the seam each checkbox names.
