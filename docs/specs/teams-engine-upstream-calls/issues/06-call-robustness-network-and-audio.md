# 06: Call robustness: network change and early audio

**What to build:** A **Call** recovers when the network changes under it (VPN switch), with meeting participants and media refreshed afterwards; outgoing camera bitrate recovers after a hiccup; call audio connects without waiting for the microphone, and the microphone opens earlier when joining unmuted; Teams accepts our audio RED and Opus sends FEC; on macOS incoming voices keep their pitch when a Bluetooth headset switches profile. See [spec](../spec.md).

**Blocked by:** 05

**Touches:** `vendor/teams-engine/crates/calling/src/call/recovery.rs`, `vendor/teams-engine/crates/calling/src/call/mic_start.rs`, `vendor/teams-engine/crates/calling/src/call/audio_switch.rs`, `vendor/teams-engine/crates/calling/src/call/setup.rs`, `vendor/teams-engine/crates/calling/src/call/media_ticks.rs`, `vendor/teams-engine/crates/calling/src/call/signaling_loop.rs`, `vendor/teams-engine/crates/calling/src/call/mod.rs`, `vendor/teams-engine/crates/calling/src/call/peer_sdp.rs`, `vendor/teams-engine/crates/calling/src/call/escalation.rs`, `vendor/teams-engine/crates/calling/src/call/commands.rs`, `vendor/teams-engine/crates/calling/src/engine.rs`, `vendor/teams-engine/crates/calling/src/control.rs`, `vendor/teams-engine/crates/calling/src/signaling.rs`, `vendor/teams-engine/crates/calling/src/sdp.rs`, `vendor/teams-engine/crates/calling/src/roster.rs`, `vendor/teams-engine/crates/calling/src/trouter_events.rs`, `vendor/teams-engine/crates/calling/src/send_control.rs`, `vendor/teams-engine/crates/calling/src/software_audio.rs`, `vendor/teams-engine/crates/calling/src/mic_warm.rs`, `vendor/teams-engine/crates/calling/src/mic_windows.rs`, `vendor/teams-engine/crates/calling/src/audio_io.rs`, `vendor/teams-engine/crates/calling/src/notices.rs`, `vendor/teams-engine/crates/calling/src/error.rs`, `vendor/teams-engine/crates/calling/src/lib.rs`, `vendor/teams-engine/vendor/webrtc-sys/src/adm_proxy.cpp`, `vendor/teams-engine/vendor/webrtc-sys/include/livekit/adm_proxy.h`, `vendor/teams-engine/vendor/webrtc-sys/src/mac_output_format_watcher.mm`, `vendor/teams-engine/vendor/webrtc-sys/build.rs`

**Status:** ready-for-agent

**Upstream commits:**

- `c5f12565` perf(calls): connect call audio without waiting for the microphone (#681)
- `77edd2ec` fix(calls): the microphone opens earlier when you join a meeting unmuted (#796)
- `1aa5c65f` fix(calls): a call recovers when the network changes under it, as on a VPN switch (#902)
- `685af822` fix(calling): let outgoing camera bitrate recover after a network hiccup (#915)
- `b5bfca1b` fix(calls): refresh meeting participants and restore media after a network change (#975)
- `f402c369` fix(calls): Teams accepts our audio RED, and Opus sends FEC against packet loss (#867)
- `86407aa5` fix(calls): incoming voices keep their pitch on macOS when a Bluetooth headset switches profile (#747)

- [ ] **Provider** `calling`: the SDP golden tests pass with RED and FEC, and our ScreenViewer answer and offer tests stay green.
- [ ] Teams Org **Provider**: the **Hub**'s call device selection and mute state still reach the engine after the mic-start change; red test first if the Provider call changes.
- [ ] macOS-only code (`86407aa5`) is taken as it is and its ledger row says `taken (not built here)`.
- [ ] Every upstream commit listed here is in the tree as one cherry-pick with paths under `vendor/teams-engine`, the upstream subject kept and an `Upstream: <sha>` trailer; its own tests run and pass in our tree (**Provider** seam: the `calling` / `session` / `chatsvc` crate tests).
- [ ] Each listed commit's ledger row says `taken`, `adapted` (what changed) or `skipped` (why).
- [ ] Our local engine behaviour stays green: ScreenViewer modalities, screen line stays one line, Personal signalling, ring and cancel, Transcript tap.
- [ ] `./scripts/quality-gate.sh` and `./scripts/check-agent-guardrails.sh` green.
