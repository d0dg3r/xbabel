# 04: Compute device, CPU cores and language reach the run

**What to build:** Settings «Rechenwerk» (Automatisch / GPU / CPU) with the detected GPU shown, or «keine GPU» / «Build ohne GPU». «CPU-Kerne» (Automatisch = half the cores, or 1 … all). «Sprache» (like InterfaceLanguage / Deutsch / English / «Automatisch erkennen»). All three values reach the transcriber call.

**Blocked by:** 02

**Status:** done

**Touches:** `crates/xbabel-app/src/controller/settings_transcript.rs`, `crates/xbabel-app/src/ui_settings/pages.rs`, `crates/xbabel-transcribe/`, `crates/xbabel-app/src/controller/call_transcript.rs`

- [x] `HubController` test: with a stand-in computer, GPU is offered only when the CUDA build and an NVIDIA GPU are both present.
- [x] `HubController` test: the stand-in transcriber receives the chosen device, core count and language.
- [x] `ui_settings/pages.rs` renders the three fields and calls the controller.
- [x] Open item from ADR-0036 checked: CPU output punctuation with «Schnell»; result noted in the ticket comments.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- Implemented on `ticket/local-call-transcript-04`. `ModelComputer` now reports the NVIDIA GPU whatever the build, plus `cuda_build()` and `cpu_cores()`; the **Hub** offers «GPU» only with both (`usable_gpu`), and the default model follows that too. `TranscribeRequest` gains `gpu`; `WhisperTranscriber` uses the GPU only in a `cuda` build and when the request asks for it.
- Hub seam: `controller/settings_transcript/run_settings.rs` (`TranscriptCompute`, `TranscriptLanguage`, choices, «GPU: <Name>» / «keine GPU» / «Build ohne GPU»), tests in `run_settings/tests.rs` with a stand-in computer and a recording transcriber. A stored «GPU» on a computer without one reads «Automatisch»; a stored core count above this computer's cores reads «Automatisch». «Sprache» replaces the InterfaceLanguage-only language from ticket 02 (default unchanged). Settings search finds «Rechenwerk», «CPU-Kerne», «Sprache». `pages.rs` renders the three rows through `transcript_choice_row`.
- ADR-0036 open item (CPU punctuation), checked 2026-12-09 with `whisper-cli` on `~/whisper-test.wav` (15.1 s German), `-l de -t 8 -bs 5`: `small` q5_1 on the CPU (`-ng`) gives full punctuation and capitals, the same text as on the GPU (2.7 s CPU, 0.4 s GPU). `large-v3-turbo` q5_0 on the CPU also gives punctuation and capitals (8.2 s CPU, 0.8 s GPU). With `-l auto` both still punctuate and detect `de`. Only without a language (`whisper-cli` defaults to `en`) does the output change: it is translated to English. The lost punctuation of the first test did not come back; «Schnell» as the CPU default stands. A longer recording is still open.
