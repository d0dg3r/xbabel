# 03: Today first glance is the companion layout

**What to build:** The first glance on **Today** is the interrupt band, then the local day's agenda as a film, then the reply-needed list. **NewsItem**s, Quick Links, and the **DraftProposal** line stay below that glance. A click on an agenda item shows the existing inspector on **Today**; the reply-needed list stays. Join from the interrupt or the inspector keeps the user on **Today**.

**Blocked by:** 02 Reply-needed list on Today

**Touches:** `crates/xbabel-app/src/controller/today.rs`, `crates/xbabel-app/src/ui_calendar/today.rs`, `crates/xbabel-app/src/ui_calendar/today_slot.rs`, `crates/xbabel-app/src/ui_calendar/inspector.rs`, `crates/xbabel-app/src/surface/today.rs`

**Status:** done

**Today** today shows: day title, date label, agenda summary chip, unread summary chip, `+ Event`, interrupt slot, agenda heading and count, agenda rows, empty agenda, inspector with «Zur Agenda», RSVP and Join, unread heading and count, unread rows, unread empty state, «Alle Chats», **DraftProposal** preview, Quick Links, and News.

- [x] **Hub**: the first glance shows a live **Call** or **MeetingStage**, the next joinable **UnifiedEvent**, the day's agenda film, and the reply-needed rows.
- [x] **Hub**: interrupt priority stays **Call**, else **MeetingStage**, else today's next joinable **UnifiedEvent**, else empty.
- [x] **Hub**: a live **Call** or **MeetingStage** stays on the interrupt band when its **Account** is outside the active **Context**.
- [x] **Hub**: Join from the interrupt band stays on **Today**.
- [x] **Hub**: the agenda film lists every **UnifiedEvent** of the local calendar day. All-day events come first, then timed ones by start, then title. Past events stay. An empty film stays and says the day is free.
- [x] **Hub**: the agenda film shows the start already stored on the **UnifiedEvent** and the color already stored on its **CalendarSource**. The headless test reads those stored values.
- [x] **Hub**: a click on an agenda film item selects that **UnifiedEvent** and shows the existing inspector on **Today**. The reply-needed list stays put.
- [x] **Hub**: «Zur Agenda» and Esc clear the event selection and show the film again. Esc leaves the **Command Palette** alone while it is open. Join from that inspector stays on **Today**. Leaving **Today**, or a **Context** change that hides the selected **UnifiedEvent**, clears the selection.
- [x] **Hub**: **Person** stays off the first glance. **NewsItem**s and Quick Links stay on **Today** below the first glance. A **DraftProposal** stays as a compact line below the first glance. `+ Event` opens the same editor as Calendar; **Today** grows no editor of its own.
- [x] Split of **Today**: day title stays; date label stays; agenda summary chip stays; unread summary chip stays and counts reply-needed rows; `+ Event` stays; interrupt slot stays as the interrupt band; agenda heading, count, and rows stay as the film; empty agenda stays; inspector, «Zur Agenda», RSVP, and Join stay; unread heading, count, rows, and empty state move into the reply-needed list on the first-glance stack; «Alle Chats» leaves; **DraftProposal** preview, Quick Links, and News stay below the first glance.
- [x] **Hub**: **Today** content fills the available width and is capped by the Today content measure token.
- [x] Shell tests name the Today view, the interrupt slot, the agenda inspector, and `main.rs` where a visible control is painted.
- [x] Headless test at the seam each checkbox names.

## Comments

- 2026-12-31 (agent): Closed on this Phoenix machine with the Ticket-12 path. Full `./scripts/quality-gate.sh` still runs `calling --test dmabuf_loopback`, which hangs the Radeon 780M. Remainder green: fmt, workspace tests excluding `calling`, `calling --lib`, named calling tests except `dmabuf_loopback` and the two red `pipewire_dmabuf` encoder tests, `video_loopback` (4 passed), `xbabel-app --check`, workspace clippy, screenshot fixtures, guardrails. `pipewire_dmabuf` is red on `feat/today-loop` `70ab65e7` as well: encoder returns `-1` instead of `1` in `linear_vpp_and_to_i420_failure_drops_single_frame_without_software_fallback` and `pipewire_dmabuf_stream_live_negotiation_and_fallback`. Ticket 03 touches no calling files. Last hang today: 00:01:07, `dmabuf_loopback`. No newer amdgpu hang after the named calling tests at 01:20.
