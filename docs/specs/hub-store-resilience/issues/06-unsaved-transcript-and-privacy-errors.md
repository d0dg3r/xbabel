# 06: Unsaved Transcript, privacy errors, retention pass

**What to build:** A **Transcript** whose save fails stays in the **Hub**, marked as not saved, and the tick retries the save (audit A6). A failed transcription leaves an error **DiagnosticEvent**. «Alle Transkripte löschen» reports its error, and the retention pass counts as done only after its deletes succeeded (audit A7). See [spec](../spec.md).

**Blocked by:** 04

**Touches:** `crates/xbabel-app/src/controller/call_transcript.rs`, `crates/xbabel-app/src/controller/settings_transcript/retention.rs`, `crates/xbabel-app/src/ui_settings/pages.rs`, `crates/xbabel-app/src/ui_calendar/call_transcripts.rs`

**Status:** done

- [x] `HubController`: when `save_transcript` fails, the finished **Transcript** is listed with its segments and marked unsaved, and an error **DiagnosticEvent** is recorded.
- [x] `HubController`: once the store accepts writes again, the next retry on the tick saves the unsaved **Transcript**, gives it its id and clears the mark.
- [x] `HubController`: a transcription job that ends with an error records an error **DiagnosticEvent**.
- [x] `HubController`: when a retention delete fails, the pass returns the error and the next tick (not a day later) runs it again.
- [x] `HubController` + `ui_settings/pages.rs`: «Alle Transkripte löschen» with a failing store returns the error and the **Settings** status line shows it.

## Comments

- 2026-12-13: Done. A refused `save_transcript` keeps the **Transcript** in `CallTranscripts::unsaved` with a stand-in id below zero; its card is `unsaved: true` with « · nicht gespeichert» / « · not saved» after the heading, and copy/delete work on it. `poll_call_transcripts` retries every unsaved **Transcript** on each tick poll (the spec said «at most once a minute»; a tick retry is cheap and simpler, the spec is updated). A failed speech run records `code=transcribe` without the transcriber's text. The retention pass sets its last-pass time only after its deletes went through, and records one event per failing streak, not one per tick. «Alle Transkripte löschen» notes `delete_transcript` and its error reaches the status line through `show_write`. Tests in `controller/call_transcript/unsaved_tests.rs` and `settings_transcript/retention/tests.rs` went RED against the old behaviour (restored temporarily), then GREEN; `alle_transkripte_loeschen_on_a_failing_store_returns_the_error` is a guard that was green on arrival.
