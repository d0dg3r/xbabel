# 09: Agenda grouped by day

**What to build:** The agenda view lists **UnifiedEvent**s under one localized date heading per day («Mittwoch, 9. Dezember» / «Wednesday, December 9»). Rows drop «| Sources: n». The join action becomes an icon button carrying the meeting platform logo, with «Beitreten» / «Join» as tooltip.

**Blocked by:** 08

**Status:** done

**Touches:** `crates/xbabel-app/src/ui_calendar/center.rs` or the agenda sibling it hands off to, the calendar controller and its catalog sibling

- [x] **Hub** (agenda): **UnifiedEvent**s grouped by local day in time order, each group with a localized date heading.
- [x] **Hub** (agenda row): no source count; the join action names the meeting platform.
- [x] The agenda renders the date headings and the join icon button with tooltip.
- [x] The allowlist rows of ticket 02 for the agenda are removed. (Ticket 02 seeded none for the agenda: «| Sources: {n}» and «Join ({platform})» matched neither scan; `calendar_agenda_meta` and `calendar_plain_badge` are deleted.)
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Done

- Agenda view data: `HubController::calendar_agenda` (+ `calendar_agenda_day_heading`) in `crates/xbabel-app/src/controller/catalog_calendar/agenda.rs`; render in `crates/xbabel-app/src/ui_calendar/grids.rs` (`render_agenda_list`, `render_agenda_row`), join button `obsidian_mark_button` in `ui_calendar/icon_button.rs`, logo mark `surface::meeting_platform_mark`.
- Tests: `agenda_groups_events_by_local_day_in_time_order`, `agenda_day_carries_a_localized_date_heading`, `agenda_row_meta_is_the_time_without_a_source_count`, `agenda_join_names_the_meeting_platform_with_a_localized_tooltip`, `every_meeting_platform_has_its_own_logo_mark`.
- The logo mark is the platform initial on its brand colour; no brand artwork is vendored.
