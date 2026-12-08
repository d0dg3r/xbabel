# 03: Calendar chevron stepping

**What to build:** `surface::calendar_step_icon(step)` returns `ChevronLeft` for the previous and `ChevronRight` for the next period. `ui_calendar/center.rs` renders those two as square icon buttons around the existing Today control, with `HubController::calendar_step_label(step)` («Zurück» / «Weiter», «Previous» / «Next») as tooltip, instead of the `◀` / `▶` text glyphs.

**Blocked by:** 01

**Status:** done

**Touches:** `crates/xbabel-app/src/surface/calendar.rs`, `crates/xbabel-app/src/surface/tests/calendar.rs`, `crates/xbabel-app/src/controller/calendar.rs`, `crates/xbabel-app/src/ui_calendar/center.rs`

- [x] **Surface** (`surface::calendar_step_icon`): previous → `ChevronLeft`, next → `ChevronRight`.
- [x] **Hub** (`HubController::calendar_step_label`): localized previous and next labels.
- [x] `crates/xbabel-app/src/ui_calendar/center.rs` no longer contains `"◀"` or `"▶"` and renders the chevron icons with those labels.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
