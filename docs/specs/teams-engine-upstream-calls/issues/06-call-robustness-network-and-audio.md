# 06: Call robustness: network change and early audio

**What to build:** A **Call** recovers when the network changes under it (VPN switch), with meeting participants and media refreshed afterwards; outgoing camera bitrate recovers after a hiccup; call audio connects without waiting for the microphone, and the microphone opens earlier when joining unmuted; Teams accepts our audio RED and Opus sends FEC; on macOS incoming voices keep their pitch when a Bluetooth headset switches profile. See [spec](../spec.md).

**Blocked by:** 05

**Touches:** `vendor/teams-engine/crates/calling/src/call/recovery.rs`, `vendor/teams-engine/crates/calling/src/call/mic_start.rs`, `vendor/teams-engine/crates/calling/src/call/audio_switch.rs`, `vendor/teams-engine/crates/calling/src/call/setup.rs`, `vendor/teams-engine/crates/calling/src/call/media_ticks.rs`, `vendor/teams-engine/crates/calling/src/call/signaling_loop.rs`, `vendor/teams-engine/crates/calling/src/call/mod.rs`, `vendor/teams-engine/crates/calling/src/call/peer_sdp.rs`, `vendor/teams-engine/crates/calling/src/call/escalation.rs`, `vendor/teams-engine/crates/calling/src/call/commands.rs`, `vendor/teams-engine/crates/calling/src/engine.rs`, `vendor/teams-engine/crates/calling/src/control.rs`, `vendor/teams-engine/crates/calling/src/signaling.rs`, `vendor/teams-engine/crates/calling/src/sdp.rs`, `vendor/teams-engine/crates/calling/src/roster.rs`, `vendor/teams-engine/crates/calling/src/trouter_events.rs`, `vendor/teams-engine/crates/calling/src/send_control.rs`, `vendor/teams-engine/crates/calling/src/software_audio.rs`, `vendor/teams-engine/crates/calling/src/mic_warm.rs`, `vendor/teams-engine/crates/calling/src/mic_windows.rs`, `vendor/teams-engine/crates/calling/src/audio_io.rs`, `vendor/teams-engine/crates/calling/src/notices.rs`, `vendor/teams-engine/crates/calling/src/error.rs`, `vendor/teams-engine/crates/calling/src/lib.rs`, `vendor/teams-engine/vendor/webrtc-sys/src/adm_proxy.cpp`, `vendor/teams-engine/vendor/webrtc-sys/include/livekit/adm_proxy.h`, `vendor/teams-engine/vendor/webrtc-sys/src/mac_output_format_watcher.mm`, `vendor/teams-engine/vendor/webrtc-sys/build.rs`

**Status:** done

**Upstream commits:**

- `c5f12565` perf(calls): connect call audio without waiting for the microphone (#681)
- `77edd2ec` fix(calls): the microphone opens earlier when you join a meeting unmuted (#796)
- `1aa5c65f` fix(calls): a call recovers when the network changes under it, as on a VPN switch (#902)
- `685af822` fix(calling): let outgoing camera bitrate recover after a network hiccup (#915)
- `b5bfca1b` fix(calls): refresh meeting participants and restore media after a network change (#975)
- `f402c369` fix(calls): Teams accepts our audio RED, and Opus sends FEC against packet loss (#867)
- `86407aa5` fix(calls): incoming voices keep their pitch on macOS when a Bluetooth headset switches profile (#747)

- [x] **Provider** `calling`: the SDP golden tests pass with RED and FEC, and our ScreenViewer answer and offer tests stay green.
- [x] Teams Org **Provider**: the **Hub**'s call device selection and mute state still reach the engine after the mic-start change; red test first if the Provider call changes.
- [x] macOS-only code (`86407aa5`) is taken as it is and its ledger row says `taken (not built here)`.
- [x] Every upstream commit listed here is in the tree as one cherry-pick with paths under `vendor/teams-engine`, the upstream subject kept and an `Upstream: <sha>` trailer; its own tests run and pass in our tree (**Provider** seam: the `calling` / `session` / `chatsvc` crate tests).
- [x] Each listed commit's ledger row says `taken`, `adapted` (what changed) or `skipped` (why).
- [x] Our local engine behaviour stays green: ScreenViewer modalities, screen line stays one line, Personal signalling, ring and cancel, Transcript tap.
- [x] `./scripts/quality-gate.sh` and `./scripts/check-agent-guardrails.sh` green.

## Comments

- 7 upstream commits in ticket order, each one commit with its upstream subject, author and an `Upstream:` trailer. `IMPORT_SHA` stays `cbff89cc`.
- `c5f12565` `adapted`: calling part applied. app-base, app-call-model and app are not vendored. `take_background` drains waiting commands into the `seen` queue and its third test gets back the two `silence_waits` asserts ticket 08 deferred; red test first. `notices.rs` takes the notice keys this pick needs. Hang-up unsileces the **Transcript** tap; red test first. Teams Org **Provider** device and mute mapping is unchanged, so no new **Provider** test.
- `77edd2ec` `taken`: applied clean; the updated `unmute_waits` test was red against our tree first. Hub device selection and mute still reach the engine.
- `1aa5c65f` `taken`: applied clean; the restart-retry test was red (compile) first.
- `685af822` `taken`: applied clean; the governor recovery test was red against our tree first.
- `b5bfca1b` `adapted`: calling part applied. app-state and docs/decisions are not vendored. `call/mod.rs` keeps `recording_tab`. `roster.rs` keeps our diagnostic summary without `role=`. The drive test builds `MeetingTarget` without `message_id` (ticket 07). Drive tests skip `tear_down`, so they unsilece the **Transcript** tap afterwards and share a tap lock with the device-track hook test; red test first.
- `f402c369` `adapted`: calling part applied clean. docs/decisions is not vendored. SDP golden tests pass with RED and FEC. ScreenViewer answer and offer tests stayed green.
- `86407aa5` `taken (not built here)`: macOS-only webrtc-sys part applied. app-base and docs/decisions are not vendored. `PATCH.md` row merged by hand.
- After every pick the ScreenViewer / ScreenSharer modality tests, the screen-line-stays-one-line test, Personal signalling, ring and cancel, and the Transcript tap stayed green.
- `./scripts/quality-gate.sh` and `./scripts/check-agent-guardrails.sh` green. Integration tip stayed `cc22cf239`.
