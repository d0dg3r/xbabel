# 04: Compute device, CPU cores and language reach the run

**What to build:** Settings «Rechenwerk» (Automatisch / GPU / CPU) with the detected GPU shown, or «keine GPU» / «Build ohne GPU». «CPU-Kerne» (Automatisch = half the cores, or 1 … all). «Sprache» (like InterfaceLanguage / Deutsch / English / «Automatisch erkennen»). All three values reach the transcriber call.

**Blocked by:** 02

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/controller/settings_transcript.rs`, `crates/xbabel-app/src/ui_settings/pages.rs`, `crates/xbabel-transcribe/`, `crates/xbabel-app/src/controller/call_transcript.rs`

- [ ] `HubController` test: with a stand-in computer, GPU is offered only when the CUDA build and an NVIDIA GPU are both present.
- [ ] `HubController` test: the stand-in transcriber receives the chosen device, core count and language.
- [ ] `ui_settings/pages.rs` renders the three fields and calls the controller.
- [ ] Open item from ADR-0036 checked: CPU output punctuation with «Schnell»; result noted in the ticket comments.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
