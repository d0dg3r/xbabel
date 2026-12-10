# 12: Settings pages

**What to build:** Every on/off choice in **Settings** (notifications, open at login, music mode, mirror, Jitsi in the **MeetingStage**, Babelfish) uses the switch of ticket 01; choices between values stay pills. Cards fill the available width up to the **Today** content measure. The config and database path line appears only on the Backup page. «Device check» and «Refresh devices» become buttons. The Backup page uses the same label size as every other page. Babelfish's translation target becomes a choice between the **InterfaceLanguage**s; the stored value keeps its current format, so an existing configuration still reads. The «Transkription» page from [local-call-transcript](../../local-call-transcript/spec.md) is included.

**Blocked by:** 01, 02, and the merge of `feat/local-call-transcript` into `main` (it adds the «Transkription» page to the same files)

**Status:** done

**Touches:** `crates/xbabel-app/src/ui_settings/pages.rs`, `crates/xbabel-app/src/ui_settings/studio.rs`, `crates/xbabel-app/src/ui_settings/backup.rs`, `crates/xbabel-app/src/ui_settings/mod.rs`, `crates/xbabel-app/src/surface/settings.rs`, the settings controller

- [x] **`surface`**: **Settings** card width is fill-available capped by the **Today** content measure.
- [x] **Hub** (storage line): the config and database path line belongs to the Backup page only.
- [x] **Hub** (Babelfish target): the choice lists the **InterfaceLanguage**s and reads an existing stored value.
- [x] `crates/xbabel-app/src/ui_settings/pages.rs` and `crates/xbabel-app/src/ui_settings/studio.rs` render every on/off field as the switch, the device actions as buttons, and the measured cards; `crates/xbabel-app/src/ui_settings/backup.rs` uses the shared label step.
- [x] The allowlist rows of ticket 02 for these pages are removed.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- Done. `surface`: `settings_card_measure` (fill-available, capped by the new `today_content_measure_px`, 1080; **Today** uses the same token) — `settings_card_fills_the_available_width_capped_by_the_today_content_measure`. Hub: `settings_storage_line` (Backup page only) — `storage_line_belongs_to_the_backup_page_only`; `babelfish_translate_target_choices` / `babelfish_translate_target` / `set_babelfish_translate_target` — `babelfish_target_choice_lists_the_interface_languages`, `babelfish_target_reads_an_existing_stored_language_tag`, `babelfish_target_choice_keeps_the_stored_language_tag_format`. The stored value stays a language tag (German writes «de-CH», English «en»; «de-*» / «en-*» read back; another tag selects nothing until the user picks). Shell scans in `controller/tests/settings_shell.rs`.
- Switch: `obsidian_switch` lost its `allow(dead_code)`; it is a tab stop (`tab_index(0)`) and paints the `ControlInteraction::Focus` ring through `focus_visible`; GPUI turns Enter/Space on a focused element into a click. Used by every on/off row on the Notifications, Startup, Devices (music, mirror, Jitsi), Transkription (switch, fallback, per **Account**) pages, Babelfish, and the connected chat accounts in `studio.rs`. Quiet hours and each **CalendarSource** stay for ticket 13 (its labels and switch).
- The Backup page moved from `studio.rs` into `backup.rs` (`hub_backup_page`); labels use the meta step via `hub_backup_field_label`. `main.rs` dropped the free-text translation input (ceiling 2161 → 2153).
- Allowlist rows removed for the Devices, News feeds, Babelfish and Backup pages (`settings_areas.rs`, `settings_news_feeds.rs`, `settings_studio.rs`, the **HubBackup** sentences of `copy_hub_3.rs`, `interface_language/mod.rs`). Plain words: «Sicherung» / «backup», «News-Feed» / «news feed», «Entwürfe» / «drafts», «Meeting-Fenster» / «meeting window». Left for others: **Account** rows (ticket 13), `today_news.rs`, `stage.rs`, `copy_teams.rs`, `copy_hub_2.rs`, `copy_calendar.rs` (not Settings pages; ticket 14 needs an owner for them).
