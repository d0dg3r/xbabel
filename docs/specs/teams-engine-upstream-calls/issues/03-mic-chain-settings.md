# 03: Mic chain settings and Provider adaptation

**What to build:** Turning noise suppression off keeps microphone gain and echo cancellation on. The engine's mic settings change shape (noise suppression becomes a noise mode plus auto gain), and the Teams Org and Jitsi **Provider**s and the **Hub**'s call device settings build against it with the same behaviour for the user as before. See [spec](../spec.md).

**Blocked by:** 01

**Touches:** `vendor/teams-engine/crates/calling/src/mic_processing.rs`, `vendor/teams-engine/crates/calling/src/mic_chain.rs`, `vendor/teams-engine/crates/calling/src/noise_stage.rs`, `vendor/teams-engine/crates/calling/src/software_audio.rs`, `vendor/teams-engine/crates/calling/src/sound_capture.rs`, `vendor/teams-engine/crates/calling/src/audio_io.rs`, `vendor/teams-engine/crates/calling/src/pcm.rs`, `vendor/teams-engine/crates/calling/src/lib.rs`, `vendor/teams-engine/crates/calling/src/call/commands.rs`, `vendor/teams-engine/vendor/webrtc-sys/src/peer_connection_factory.*`, `vendor/teams-engine/vendor/webrtc-sys/include/livekit/peer_connection_factory.h`, `vendor/teams-engine/vendor/libwebrtc/src/peer_connection_factory.rs`, `vendor/teams-engine/vendor/libwebrtc/src/native/peer_connection_factory.rs`, `crates/xbabel-teams/src/org_call/devices.rs`, `crates/xbabel-jitsi/src/live_ports.rs`

**Status:** ready-for-agent

**Upstream commits:**

- `8966371f` fix(calls): turning noise suppression off keeps mic gain and echo cancellation on (#232)

- [ ] Teams Org **Provider** (`xbabel-teams`): a red test first for mapping the **Hub**'s noise suppression choice to the new mic settings (off keeps gain and echo cancellation), then green.
- [ ] Jitsi **Provider** (`xbabel-jitsi`): same mapping, red then green.
- [ ] Our local `software_audio` changes (Transcript tap after the mic chain) keep working with the new settings.
- [ ] Every upstream commit listed here is in the tree as one cherry-pick with paths under `vendor/teams-engine`, the upstream subject kept and an `Upstream: <sha>` trailer; its own tests run and pass in our tree (**Provider** seam: the `calling` / `session` / `chatsvc` crate tests).
- [ ] Each listed commit's ledger row says `taken`, `adapted` (what changed) or `skipped` (why).
- [ ] Our local engine behaviour stays green: ScreenViewer modalities, screen line stays one line, Personal signalling, ring and cancel, Transcript tap.
- [ ] `./scripts/quality-gate.sh` and `./scripts/check-agent-guardrails.sh` green.
