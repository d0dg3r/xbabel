# 12: Settings pages

**What to build:** Every on/off choice in **Settings** (notifications, open at login, music mode, mirror, Jitsi in the **MeetingStage**, Babelfish) uses the switch of ticket 01; choices between values stay pills. Cards fill the available width up to the **Today** content measure. The config and database path line appears only on the Backup page. «Device check» and «Refresh devices» become buttons. The Backup page uses the same label size as every other page. Babelfish's translation target becomes a choice between the **InterfaceLanguage**s; the stored value keeps its current format, so an existing configuration still reads. The «Transkription» page from [local-call-transcript](../../local-call-transcript/spec.md) is included.

**Blocked by:** 01, 02, and the merge of `feat/local-call-transcript` into `main` (it adds the «Transkription» page to the same files)

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/ui_settings/pages.rs`, `crates/xbabel-app/src/ui_settings/studio.rs`, `crates/xbabel-app/src/ui_settings/backup.rs`, `crates/xbabel-app/src/ui_settings/mod.rs`, `crates/xbabel-app/src/surface/settings.rs`, the settings controller

- [ ] **`surface`**: **Settings** card width is fill-available capped by the **Today** content measure.
- [ ] **Hub** (storage line): the config and database path line belongs to the Backup page only.
- [ ] **Hub** (Babelfish target): the choice lists the **InterfaceLanguage**s and reads an existing stored value.
- [ ] `crates/xbabel-app/src/ui_settings/pages.rs` and `crates/xbabel-app/src/ui_settings/studio.rs` render every on/off field as the switch, the device actions as buttons, and the measured cards; `crates/xbabel-app/src/ui_settings/backup.rs` uses the shared label step.
- [ ] The allowlist rows of ticket 02 for these pages are removed.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
