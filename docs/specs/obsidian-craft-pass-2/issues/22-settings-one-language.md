# 22: Settings in one language

**What to build:** German **Settings** still shows two English words. The first is the page heading and navigation entry «Accounts». The second is «Stop» in the Teams-Sessions row, right below the card's «Stoppen». In a German **Hub**, both read in German, and the same action has the same verb everywhere. The Teams-Sessions row also draws `teams_start_status` raw (left by ticket 21, whose Touches did not include `studio.rs`): it shows a Hub sentence in the **InterfaceLanguage** instead, reusing ticket 21's account-card sentence. The English **Hub** is unchanged. Found by ticket 14's screenshot run.

**Blocked by:** 21

**Status:** done

**Touches:** `crates/xbabel-app/src/controller/interface_language/` (catalog), `crates/xbabel-app/src/ui_settings/studio.rs`, `crates/xbabel-app/src/controller/settings_accounts/error_sentence.rs`

- [x] **Hub** (accounts heading): the **Settings** accounts heading and navigation label read in German in a German **Hub** and in English in an English **Hub**.
- [x] **Hub** (session stop): the Teams-Sessions stop action uses the same catalog verb as the **Account** card's stop action, in both languages.
- [x] **Hub** (session status): the Teams-Sessions row status is a localized sentence; a raw browser or **Provider** text never appears in it.
- [x] `ui_settings/studio.rs` draws all three from the Hub (shell test).
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- Done on `ticket/obsidian-craft-pass-2-22`. The glossary prescribes no German word for **Account**; the catalog already says «Konto löschen» and the rail says «N Konten eingerichtet», so the heading and navigation entry read «Konten» (`settings_accounts_area_name`, `interface_language/copy_hub_3.rs`). The stop verb is one catalog entry `settings_stop_action` («Stoppen» / «Stop»): `settings_account_action_label(Stop)` routes to it (`settings_accounts.rs` ceiling 1672 → 1669) and the Teams-Sessions row draws it. The row status is `settings_teams_session_status` in `controller/settings_accounts/error_sentence.rs`, the same sentence as ticket 21's **Account** card; the raw text stays in the log. Hub tests in `controller/settings_accounts_tests/teams_sessions_row.rs` and `controller/settings_areas.rs`, shell scans in `controller/tests/settings_shell.rs`. Not changed: the row's `onboarding_notice` literals («Teams-Session gestoppt.», «Teams-Session sichtbar.») stay German-only in an English **Hub**.
