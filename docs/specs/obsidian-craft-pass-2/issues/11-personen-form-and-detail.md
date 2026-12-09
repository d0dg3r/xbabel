# 11: Personen form, address-book hint, and detail

**What to build:** The new-**Person** form becomes a card with labelled fields and a visible **AddressBookSource** choice. When no enabled, writable **AddressBookSource** exists, `UserPlus` shows «Schalte unter Settings → Accounts ein Adressbuch ein» / «Switch on an address book under Settings → Accounts» with a control that opens **Settings** at the **Account**s area, instead of a form whose Save silently does nothing. [ADR-0028](../../../adr/0028-explicit-address-book-writes.md) is unchanged: a new **Person** is only written to the chosen source. The directory group label reads «Verzeichnis» / «Directory» in sentence case, and **DirectoryPerson** hits drop the **Account** label as secondary line. The **Person** detail reaches the list's level: header with avatar and name, reach-out actions as icon buttons, mail and phone as rows. The detail was not captured in the audit; derive it from [people](../../people/spec.md) and capture a screenshot while implementing.

**Blocked by:** 01, 02

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/ui_people.rs`, `crates/xbabel-app/src/controller/people_list_view.rs` or a new sibling (`crates/xbabel-app/src/controller/people.rs` is frozen)

- [ ] **Hub** (new Person entry): with no enabled, writable **AddressBookSource**, the entry yields the localized hint and the **Settings** target; with one, it yields the form and its source choice.
- [ ] **Hub** (Settings jump): the hint's control selects **Settings** at the **Account**s area.
- [ ] **Hub** (directory hit): the secondary line is mail or phone, never the **Account** label.
- [ ] `crates/xbabel-app/src/ui_people.rs` renders the form card, the hint, the sentence-case group label, and the detail header with icon-button actions.
- [ ] A screenshot of the **Person** detail is attached to this ticket under Comments.
- [ ] The allowlist rows of ticket 02 for **Personen** are removed.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
