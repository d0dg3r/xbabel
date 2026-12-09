# 07: Start mode, request language, write timing and «Transkript bereit»

**What to build:** «Startmodus» Aus / Eigene Stimme / Ganzer Call; for *Whole call* the request is only prepared, never sent. «Sprache der Anfrage» DE+EN / DE / EN, with a text preview in Settings. «Transkript schreiben» gleich nach dem Call / nur auf Klick, the latter with «Jetzt schreiben» at the Conversation. A desktop notice «Transkript bereit» follows the notification switch and QuietHours.

**Blocked by:** 05

**Status:** done

**Touches:** `crates/xbabel-app/src/controller/settings_transcript.rs`, `crates/xbabel-app/src/ui_settings/pages.rs`, `crates/xbabel-app/src/controller/call_transcript.rs`, `crates/xbabel-app/src/controller/notification_sound.rs`, `crates/xbabel-app/src/ui_call_cockpit/dial.rs`

- [x] `HubController` test: each start mode applies at Call start; *Whole call* prepares the request without sending it.
- [x] `HubController` test: the request text follows «Sprache der Anfrage».
- [x] `HubController` test: «nur auf Klick» stores the job until «Jetzt schreiben».
- [x] `HubController` test: «Transkript bereit» is raised only when notifications are on and outside QuietHours.
- [x] `ui_settings/pages.rs` renders the fields and preview; the Conversation view shows «Jetzt schreiben»; both call the controller.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- Implemented on `ticket/local-call-transcript-07`. Settings: `controller/settings_transcript/call_settings.rs` («Startmodus», «Rückfall auf eigene Stimme», «Sprache der Anfrage» with `transcript_request_preview`, «Transkript schreiben»), tests in `call_settings/tests.rs`. The «Transkription» field list and labels moved out of `settings_areas.rs` into `settings_transcript/fields.rs` (production shrinks; the file stays under the ceiling at 1175 lines with the updated «Sprache» search test). New config keys in `TranscriptionConfig`: `start_mode`, `own_voice_fallback`, `request_language`, `write_mode`; all `None` mean the spec defaults, so they travel in a **HubBackup** like the rest.
- Start mode: the **Hub** tick (`poll_call_transcripts` → `apply_transcript_start_mode`) applies it once per connected **Call** (keyed by **Account** and Call start), not on the `Connected` event, because `call.rs` is frozen and Jitsi reports its tiles after `Connected`. «Ganzer Call» only prepares the request (`start_whole_call_transcript`); sending stays the user's click (ADR-0013). When the **Provider** reports no **Participant**s at that tick, «Ganzer Call» starts nothing. The «Aus» test passed on its first run (pin).
- Fallback: the microphone tap keeps running as the clock of the remote side (the engine tap cannot pause without losing the clock), so the **Hub** records when the microphone counts (`own_windows`) and silences the microphone outside them before the speech run. With the fallback off and nobody agreeing, no **Transcript** is written.
- «Nur auf Klick»: the finished capture waits in memory (`WaitingRun`) until «Jetzt schreiben» (`write_transcript_now`, button in `ui_calendar/call_transcripts.rs`); turning transcription off drops it. It is lost when the **Hub** quits (the audio never touches the disk).
- «Transkript bereit»: `take_transcript_ready_notice(local_hour)` in `controller/call_transcript/ready.rs`, raised only with the **Hub** notification switch («Benachrichtigungen») on and outside the **QuietHours** of the **Account**'s context; `hub_tick.rs` passes the shell's hour (no wall-clock read in the controller) and shows it through `notify_rust`. The body names the **Conversation**.
- Two existing search tests now also list the new hits: «sprache» finds «Sprache der Anfrage», «Start» finds «Startmodus».
- `ui_call_cockpit/dial.rs`, `notification_sound.rs`, `main.rs` and `call_cockpit.rs` unchanged: the cockpit consent strip from 05 already shows the prepared request.

- Review fix (`ticket/local-call-transcript-review`): «Ganzer Call» as start mode no longer gives up when the **Provider** reports no **Participant**s at the first tick; it tries again on each tick until tiles appear, still only preparing the request (`start_mode_ganzer_call_prepares_the_request_once_tiles_arrive_after_connected`). «Nur auf Klick» now shows beside «Jetzt schreiben» that the audio is lost when xbabel quits («Der Ton geht verloren, wenn xbabel beendet wird.» / «The audio is lost when xbabel quits.»). Also closed in the same pass: turning transcription off forgets a speech run already going, so its result is never stored; the cockpit shows «Transkript: 4-Stunden-Grenze erreicht» once the tap reports its cap (`CallAudioTap::reached_cap`); the model download notice keeps a refusal code and is drawn in the current **InterfaceLanguage**.
