# 08: Retention, storage, per-Account permission and HubBackup

**What to build:** «Aufbewahren» immer / 30 / 90 / 365 Tage, applied at start and daily. «Speicher» shows usage in MB and «Alle Transkripte löschen» with a confirmation. «Pro Account» allows or forbids the feature; a forbidden Account shows no control in the cockpit. HubBackup restores the settings, but never models or Transcripts.

**Blocked by:** 02

**Status:** done

**Touches:** `crates/xbabel-app/src/controller/settings_transcript.rs`, `crates/xbabel-app/src/ui_settings/pages.rs`, `crates/xbabel-store/src/sqlite_transcripts.rs`, `crates/xbabel-app/src/controller/hub_backup.rs`, `crates/xbabel-app/src/controller/call_transcript.rs`

- [x] `HubController` test: Transcripts older than the retention are removed at start and on the daily pass (stand-in clock).
- [x] `HubController` test: usage reports the stored size; «Alle Transkripte löschen» empties the store after confirmation.
- [x] `HubController` test: a forbidden Account gets no «Transkript» control.
- [x] `HubController` test: a HubBackup round trip restores the settings and carries no model or Transcript.
- [x] `ui_settings/pages.rs` renders the fields and calls the controller.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- Implemented on `ticket/local-call-transcript-08`. Settings: `controller/settings_transcript/retention.rs` («Aufbewahren», «Speicher», «Alle Transkripte löschen» with its question «N Transkripte endgültig löschen?» and «Löschen» / «Abbrechen»), tests in `retention/tests.rs`; `controller/settings_transcript/accounts.rs` («Pro Account»), tests in `accounts/tests.rs`. New config keys in `TranscriptionConfig`: `retention_days` (`None` is «Immer») and `forbidden_accounts` (empty: every **Account** may).
- Retention: `apply_transcript_retention(now_epoch_secs)` runs on the first **Hub** tick and then once a day; `hub_tick.rs` passes `now.timestamp()` (no clock read in the controller). It deletes **Transcript**s whose **Call** started before the chosen age, with their consent records; a **Transcript** without a start time stays. Changing «Aufbewahren» makes the next tick run a pass.
- «Speicher» counts the files of ready models and the text of the stored **Transcript**s (decimal MB, as the model sizes). The confirmation reuses the HubBackup «Ersetzen» pattern: a warning line with confirm and cancel buttons; confirming without asking deletes nothing.
- A forbidden **Account** gets no «Transkript» control (so «Startmodus» starts nothing either), and forbidding it during a running capture stops the capture and drops the audio. Rows list `HubConfig.accounts`.
- HubBackup: `hub_backup_tests/transcription.rs` pins that the settings come back, that no **Transcript** travels, and that the sealed file stays far smaller than a 1 MB stand-in model. All three passed on their first run (the backup already carried only the configuration); `hub_backup.rs` itself is unchanged.
- `settings_areas.rs` shrinks (1175 → 1168): the transcript label arm became the last catch-all into `fields.rs`. `main.rs` and `call_cockpit.rs` unchanged.
