# 07: Start mode, request language, write timing and «Transkript bereit»

**What to build:** «Startmodus» Aus / Eigene Stimme / Ganzer Call; for *Whole call* the request is only prepared, never sent. «Sprache der Anfrage» DE+EN / DE / EN, with a text preview in Settings. «Transkript schreiben» gleich nach dem Call / nur auf Klick, the latter with «Jetzt schreiben» at the Conversation. A desktop notice «Transkript bereit» follows the notification switch and QuietHours.

**Blocked by:** 05

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/controller/settings_transcript.rs`, `crates/xbabel-app/src/ui_settings/pages.rs`, `crates/xbabel-app/src/controller/call_transcript.rs`, `crates/xbabel-app/src/controller/notification_sound.rs`, `crates/xbabel-app/src/ui_call_cockpit/dial.rs`

- [ ] `HubController` test: each start mode applies at Call start; *Whole call* prepares the request without sending it.
- [ ] `HubController` test: the request text follows «Sprache der Anfrage».
- [ ] `HubController` test: «nur auf Klick» stores the job until «Jetzt schreiben».
- [ ] `HubController` test: «Transkript bereit» is raised only when notifications are on and outside QuietHours.
- [ ] `ui_settings/pages.rs` renders the fields and preview; the Conversation view shows «Jetzt schreiben»; both call the controller.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
