# 06: Calls side column

**What to build:** The side column of **Calls** becomes cards. «Anrufen» / «Call»: one field for a **Person**, a number, or an email with a `Phone` icon button, keeping everything the current person search offers. «Meeting beitreten» / «Join meeting»: the link field with a `LogIn` icon button. «Kurzwahl» / «Speed dial»: the **SpeedDial** entries. History: each row is a row card with avatar, a direction icon (`PhoneOutgoing`, `PhoneIncoming`, `PhoneMissed`), duration, and date, with the **Provider** micro-icon instead of the **Account** label.

**Blocked by:** 01, 02

**Status:** done

**Touches:** `crates/xbabel-app/src/ui_calendar/calls.rs`, `crates/xbabel-app/src/surface/calls.rs`, `crates/xbabel-app/src/controller/dial.rs`, the **InterfaceLanguage** catalog

- [x] **Hub** (call field): one field resolves a directory **Person**, a number, and an email the way the two former fields did.
- [x] **Hub** (card titles): «Anrufen», «Meeting beitreten», «Kurzwahl» and their English forms.
- [x] **Hub** (history row): direction (outgoing, incoming, missed), duration, date, and **Provider**; no **Account** label.
- [x] `crates/xbabel-app/src/ui_calendar/calls.rs` renders the three cards with icon buttons and the history through the row card.
- [x] The allowlist rows of ticket 02 for **Calls** are removed.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- Tests: `controller::dial::tests::{the_call_field_places_a_number_on_its_sip_account, the_call_field_places_an_email_on_the_account_that_reaches_it, the_call_field_lists_a_directory_person_from_the_same_text, enter_in_the_call_field_on_calls_places_the_number, enter_in_the_shared_field_on_chats_places_no_call}` (call field); `german_calls_cards_are_anrufen_meeting_beitreten_and_kurzwahl`, `english_calls_cards_are_call_join_meeting_and_speed_dial` (card titles); `controller::call_history::tests::{idle_calls_list_a_past_call_with_direction_icon_time_duration_and_provider_not_account, a_missed_call_row_shows_the_missed_icon_and_verpasst, an_english_missed_call_row_says_missed, an_answered_incoming_call_row_shows_the_incoming_icon}` (history row); `the_calls_shell_paints_three_cards_with_icon_buttons_and_history_row_cards` (shell wiring, `calls.rs` + `main.rs`).
- The call field is the shared person field (`render_compact_directory_search`, width owned by ticket 04); the separate dial input is gone. Each card's icon button sits in the card header, because the 265px field plus a button does not fit the 340px column.
