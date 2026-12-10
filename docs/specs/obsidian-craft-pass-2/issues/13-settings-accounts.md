# 13: Settings Accounts

**What to build:** The **Account** card shows its server URL on one truncated line and its capabilities as plain-word chips («Kalender», «Chat», «Mail», «Adressbuch», «Präsenz», «Meeting» and their English forms) instead of code names. The card that lists every **CalendarSource** across **Account**s is headed «Alle Kalender» / «All calendars» instead of «Remove account». Each **CalendarSource** on/off uses the switch. The quiet-hours labels («Arbeit (08-18h)», «Privat (08-22h)») are English in an English **Hub**.

**Blocked by:** 12

**Status:** done

**Touches:** `crates/xbabel-app/src/ui_settings/accounts.rs`, `crates/xbabel-app/src/ui_settings/studio.rs`, `crates/xbabel-app/src/ui_settings/studio_cards.rs`, `crates/xbabel-app/src/controller/settings_areas.rs`, a sibling of `crates/xbabel-app/src/controller/settings_accounts.rs` (frozen)

- [x] **Hub** (capability chips): each **Account** capability maps to a localized plain word; no compound glossary identifier.
- [x] **Hub** (all-calendars heading): «Alle Kalender» / «All calendars».
- [x] **Hub** (quiet-hours labels): follow the **InterfaceLanguage**.
- [x] `crates/xbabel-app/src/ui_settings/accounts.rs` renders the one-line URL and the chips; `crates/xbabel-app/src/ui_settings/studio.rs` renders the new heading and each **CalendarSource** switch.
- [x] The allowlist rows of ticket 02 for **Account**s are removed.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- Review sweep: the calendar week sidebar (`crates/xbabel-app/src/ui_calendar/week.rs`, the sources heading above the source list) calls the same `settings_calendar_sources_heading(n)` as Settings, so an English **Hub** shows «CalendarSources (n)» there too. Fix it together with the Settings heading in this ticket (one catalog method, both call sites), and keep a shell test for both.
- Implementer: capabilities come from one `AccountCapability` map (`controller/settings_accounts/capabilities.rs`, moved out of the frozen `settings_accounts.rs`, which shrank to 1790), shared by the **Account** card and the **Provider** catalog tile («Kalender», «Chat», «Kanal», «Anruf», «Präsenz», «Mail», «Adressbuch», «Meeting» / English forms). The «Alle Kalender» heading is the `AccountRemove` field label, so Settings search finds the card by its title. The three source headings on the **Account** card read «Calendar sources (n)», «Mail sources (n)», «Address books (n)» in English; the week sidebar shares the first. Quiet hours: `settings_quiet_hours_window(ContextKind)` beside the switch. Both the «Alle Kalender» rows and the **Account** card's calendar rows draw `obsidian_switch`. Tests: `english_google_account_capabilities_are_plain_word_chips`, `english_google_catalog_tile_lists_plain_word_capabilities`, `english_card_of_every_calendar_is_headed_all_calendars`, `english_{calendar,mail,address_book}_sources_heading_is_plain_words`, `english_{work,personal}_quiet_hours_window_reads_*`, and the `settings_shell` scans (quiet-hours switches, `all_calendars_rows_draw_the_shared_switch`, `account_card_calendar_rows_draw_the_shared_switch`, `account_card_draws_each_capability_as_a_chip`, `account_card_server_url_stays_on_one_truncated_line`, `account_list_row_identity_stays_on_one_truncated_line`, `all_calendars_card_draws_its_hub_heading`, `account_card_and_week_sidebar_draw_the_same_calendar_sources_heading`).
