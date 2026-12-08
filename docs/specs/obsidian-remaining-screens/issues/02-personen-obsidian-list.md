# 02: Personen list header, row cards, and empty states

**What to build:** `HubController::personen_list_header()` returns the localized title (`Personen` / `People`) and the number of listed **Person** rows (directory hits not counted). `HubController::personen_list_placeholder()` returns the calm empty-state sentence for the list: none when rows exist, the no-hit sentence while a search query has no hits, otherwise the no-**Person** sentence. `HubController::person_sheet_placeholder()` returns the sentence shown while no **Person** is selected. `ui_people.rs` renders the header (`Users` icon, title, count pill, `UserPlus` icon button with the existing new-**Person** label as tooltip), **Person** rows as elevated cards (34px avatar inside, name Medium, first mail or phone as a secondary line, hover wash, Champagne active bar), **DirectoryPerson** hits under a «Verzeichnis» / «Directory» group label with `MessageSquare`, `Phone`, and `UserPlus` icon buttons, and the calm icon empty states for list and sheet.

**Blocked by:** 01

**Status:** done

**Touches:** `crates/xbabel-app/src/controller/people_list_view.rs`, `crates/xbabel-app/src/controller/mod.rs`, `crates/xbabel-app/src/ui_people.rs`

- [x] **Hub** (`HubController::personen_list_header`): title follows the **InterfaceLanguage**, and the count equals the listed **Person** rows and ignores **DirectoryPerson** hits.
- [x] **Hub** (`HubController::personen_list_placeholder`): `None` with rows; the no-hit sentence for a query without hits; the no-**Person** sentence otherwise; both localized.
- [x] **Hub** (`HubController::person_sheet_placeholder`): a localized sentence while no **Person** is selected, `None` once one is.
- [x] **Hub** (`HubController::personen_directory_heading`): «Verzeichnis» / «Directory».
- [x] `crates/xbabel-app/src/ui_people.rs` calls those four methods for the header, the group label, and both empty states.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
