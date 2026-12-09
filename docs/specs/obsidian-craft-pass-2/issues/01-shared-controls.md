# 01: Shared controls — switch, segmented control, row card

**What to build:** Three shared **Hub** components on Obsidian Craft roles. A switch for exactly two states that mean on and off. A segmented control for a small set of values. One row card for **Person**, **Conversation**, and **Channel** rows: 34px avatar or logo inside the card, name in Medium, optional secondary line, hover wash, Champagne active bar, and one fixed height with or without a secondary line. Two adopt at once: the **Personen** list renders its rows through the row card, and the calendar view switch becomes a segmented «Tag | Woche | Monat | Agenda» / «Day | Week | Month | Agenda» without digits. The switch gets its first user in ticket 12.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

**Touches:** a new sibling of `crates/xbabel-app/src/surface/mod.rs` (that file is at 1148 of 1200 lines), new component files under `crates/xbabel-app/src/ui_calendar/`, `crates/xbabel-app/src/ui_people.rs`, `crates/xbabel-app/src/ui_calendar/center.rs`, `crates/xbabel-app/src/controller/catalog_calendar.rs` (frozen: may only shrink)

- [ ] **`surface`**: switch geometry and token roles for on, off, hover, and focus.
- [ ] **`surface`**: segmented control geometry and token roles for the active and the inactive segment.
- [ ] **`surface`**: row card height is the same with and without a secondary line; avatar 34px; Champagne active bar 2px.
- [ ] **Hub** (calendar view labels): «Tag», «Woche», «Monat», «Agenda» in German and «Day», «Week», «Month», «Agenda» in English, without digits; the test that expects «1 Tag» changes with it.
- [ ] `crates/xbabel-app/src/ui_people.rs` renders **Person** rows and **DirectoryPerson** hits through the row card.
- [ ] `crates/xbabel-app/src/ui_calendar/center.rs` renders the calendar view switch through the segmented control.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
