# 11: Personen form, address-book hint, and detail

**What to build:** The new-**Person** form becomes a card with labelled fields and a visible **AddressBookSource** choice. When no enabled, writable **AddressBookSource** exists, `UserPlus` shows «Schalte unter Settings → Accounts ein Adressbuch ein» / «Switch on an address book under Settings → Accounts» with a control that opens **Settings** at the **Account**s area, instead of a form whose Save silently does nothing. [ADR-0028](../../../adr/0028-explicit-address-book-writes.md) is unchanged: a new **Person** is only written to the chosen source. The directory group label reads «Verzeichnis» / «Directory» in sentence case, and **DirectoryPerson** hits drop the **Account** label as secondary line. The **Person** detail reaches the list's level: header with avatar and name, reach-out actions as icon buttons, mail and phone as rows. The detail was not captured in the audit; derive it from [people](../../people/spec.md) and capture a screenshot while implementing.

**Blocked by:** 01, 02

**Status:** ready-for-human

**Touches:** `crates/xbabel-app/src/ui_people.rs`, `crates/xbabel-app/src/controller/people_list_view.rs` or a new sibling (`crates/xbabel-app/src/controller/people.rs` is frozen)

- [x] **Hub** (new Person entry): with no enabled, writable **AddressBookSource**, the entry yields the localized hint and the **Settings** target; with one, it yields the form and its source choice.
- [x] **Hub** (Settings jump): the hint's control selects **Settings** at the **Account**s area.
- [x] **Hub** (directory hit): the secondary line is mail or phone, never the **Account** label.
- [x] `crates/xbabel-app/src/ui_people.rs` renders the form card, the hint, the sentence-case group label, and the detail header with icon-button actions.
- [ ] A screenshot of the **Person** detail is attached to this ticket under Comments.
- [x] The allowlist rows of ticket 02 for **Personen** are removed. (One row: `address_book.rs "AddressBookSource fehlt"`, now «Adressbuch fehlt». `copy_hub_3.rs "AddressBookSources ({count})"` is a **Settings** heading and stays for ticket 13.)
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Done

- View data: `HubController::personen_new_entry` / `open_personen_address_book_settings` in `crates/xbabel-app/src/controller/personen_new_entry.rs`; `personen_directory_secondary` in `crates/xbabel-app/src/controller/people_list_view.rs`; `person_detail_actions` / `person_detail_rows` in `crates/xbabel-app/src/controller/person_detail_view.rs`. Shell: `crates/xbabel-app/src/ui_people.rs`.
- Tests: `new_person_entry_without_an_address_book_hints_at_settings_accounts`, `new_person_entry_with_a_switched_on_address_book_offers_the_form_and_its_source_choice`, `address_book_hint_control_opens_settings_at_the_accounts_area`, `personen_directory_hit_secondary_line_is_its_mail_not_the_account_label`, `person_detail_offers_each_reach_out_path_as_an_icon_button_with_a_tooltip`, `person_detail_lists_mail_then_phone_as_rows`, and the `ui_people.rs` wiring tests in `crates/xbabel-app/src/controller/people_tests/shell.rs`.
- «Writable» means switched on: every **AddressBookSourceKind** accepts the ADR-0028 write, and the config carries no read-only flag. The form preselects the first switched-on source in the visible segmented control; Save still writes only to the chosen one.

## Comments

- Screenshot of the **Person** detail: not captured. The detail needs a selected **Person**; an isolated profile has none, and launching the GUI against the real Hub profile would touch live **Account**s. Capture it in the ticket 14 screenshot run.
- Orchestrator: code merged into `feat/obsidian-craft-pass-2`; every code checkbox is green. Status is `ready-for-human` because the only open box is the **Person** detail screenshot, which needs a profile with at least one **Person** and must not run against live **Account**s without the user. Ticket 14's screenshot run covers the same screen; tick this box there.
