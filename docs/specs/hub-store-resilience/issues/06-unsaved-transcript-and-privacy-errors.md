# 06: Unsaved Transcript, privacy errors, retention pass

**What to build:** A **Transcript** whose save fails stays in the **Hub**, marked as not saved, and the tick retries the save (audit A6). A failed transcription leaves an error **DiagnosticEvent**. «Alle Transkripte löschen» reports its error, and the retention pass counts as done only after its deletes succeeded (audit A7). See [spec](../spec.md).

**Blocked by:** 04

**Touches:** `crates/xbabel-app/src/controller/call_transcript.rs`, `crates/xbabel-app/src/controller/settings_transcript/retention.rs`, `crates/xbabel-app/src/ui_settings/pages.rs`, `crates/xbabel-app/src/ui_calendar/call_transcripts.rs`

**Status:** ready-for-agent

- [ ] `HubController`: when `save_transcript` fails, the finished **Transcript** is listed with its segments and marked unsaved, and an error **DiagnosticEvent** is recorded.
- [ ] `HubController`: once the store accepts writes again, the next retry on the tick saves the unsaved **Transcript**, gives it its id and clears the mark.
- [ ] `HubController`: a transcription job that ends with an error records an error **DiagnosticEvent**.
- [ ] `HubController`: when a retention delete fails, the pass returns the error and the next tick (not a day later) runs it again.
- [ ] `HubController` + `ui_settings/pages.rs`: «Alle Transkripte löschen» with a failing store returns the error and the **Settings** status line shows it.
