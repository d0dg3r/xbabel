# 13: Settings Accounts

**What to build:** The **Account** card shows its server URL on one truncated line and its capabilities as plain-word chips («Kalender», «Chat», «Mail», «Adressbuch», «Präsenz», «Meeting» and their English forms) instead of code names. The card that lists every **CalendarSource** across **Account**s is headed «Alle Kalender» / «All calendars» instead of «Remove account». Each **CalendarSource** on/off uses the switch. The quiet-hours labels («Arbeit (08-18h)», «Privat (08-22h)») are English in an English **Hub**.

**Blocked by:** 12

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/ui_settings/accounts.rs`, `crates/xbabel-app/src/ui_settings/studio.rs`, `crates/xbabel-app/src/ui_settings/studio_cards.rs`, `crates/xbabel-app/src/controller/settings_areas.rs`, a sibling of `crates/xbabel-app/src/controller/settings_accounts.rs` (frozen)

- [ ] **Hub** (capability chips): each **Account** capability maps to a localized plain word; no compound glossary identifier.
- [ ] **Hub** (all-calendars heading): «Alle Kalender» / «All calendars».
- [ ] **Hub** (quiet-hours labels): follow the **InterfaceLanguage**.
- [ ] `crates/xbabel-app/src/ui_settings/accounts.rs` renders the one-line URL and the chips; `crates/xbabel-app/src/ui_settings/studio.rs` renders the new heading and each **CalendarSource** switch.
- [ ] The allowlist rows of ticket 02 for **Account**s are removed.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- Review sweep: the calendar week sidebar (`crates/xbabel-app/src/ui_calendar/week.rs`, the sources heading above the source list) calls the same `settings_calendar_sources_heading(n)` as Settings, so an English **Hub** shows «CalendarSources (n)» there too. Fix it together with the Settings heading in this ticket (one catalog method, both call sites), and keep a shell test for both.
