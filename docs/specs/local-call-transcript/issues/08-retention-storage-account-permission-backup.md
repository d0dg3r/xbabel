# 08: Retention, storage, per-Account permission and HubBackup

**What to build:** «Aufbewahren» immer / 30 / 90 / 365 Tage, applied at start and daily. «Speicher» shows usage in MB and «Alle Transkripte löschen» with a confirmation. «Pro Account» allows or forbids the feature; a forbidden Account shows no control in the cockpit. HubBackup restores the settings, but never models or Transcripts.

**Blocked by:** 02

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/controller/settings_transcript.rs`, `crates/xbabel-app/src/ui_settings/pages.rs`, `crates/xbabel-store/src/sqlite_transcripts.rs`, `crates/xbabel-app/src/controller/hub_backup.rs`, `crates/xbabel-app/src/controller/call_transcript.rs`

- [ ] `HubController` test: Transcripts older than the retention are removed at start and on the daily pass (stand-in clock).
- [ ] `HubController` test: usage reports the stored size; «Alle Transkripte löschen» empties the store after confirmation.
- [ ] `HubController` test: a forbidden Account gets no «Transkript» control.
- [ ] `HubController` test: a HubBackup round trip restores the settings and carries no model or Transcript.
- [ ] `ui_settings/pages.rs` renders the fields and calls the controller.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
