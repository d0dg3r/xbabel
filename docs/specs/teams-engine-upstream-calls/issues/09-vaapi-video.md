# 09: VA-API hardware video

**What to build:** On Linux, camera video is encoded and incoming video decoded through VA-API where a working driver exists, padded frames and fallback surface uploads work, a broken driver falls back to software through an isolated probe, probing never blocks the async runtime, and incoming I420 and NV12 frames are converted to BGRA without extra copies. See [spec](../spec.md).

**Blocked by:** 08

**Touches:** `vendor/teams-engine/vendor/webrtc-sys/src/vaapi/`, `vendor/teams-engine/vendor/webrtc-sys/src/vaapi_probe.*`, `vendor/teams-engine/vendor/webrtc-sys/include/livekit/vaapi_probe.h`, `vendor/teams-engine/vendor/webrtc-sys/src/video_encoder_factory.cpp`, `vendor/teams-engine/vendor/webrtc-sys/src/video_decoder_factory.cpp`, `vendor/teams-engine/vendor/webrtc-sys/include/livekit/video_encoder_factory.h`, `vendor/teams-engine/vendor/webrtc-sys/include/livekit/video_decoder_factory.h`, `vendor/teams-engine/vendor/webrtc-sys/src/video_frame_buffer.cpp`, `vendor/teams-engine/vendor/webrtc-sys/src/lib.rs`, `vendor/teams-engine/vendor/webrtc-sys/build.rs`, `vendor/teams-engine/vendor/libwebrtc/src/video_frame.rs`, `vendor/teams-engine/vendor/libwebrtc/src/native/video_frame.rs`, `vendor/teams-engine/crates/calling/src/vaapi_probe.rs`, `vendor/teams-engine/crates/calling/src/video_frame.rs`, `vendor/teams-engine/crates/calling/src/devices.rs`, `vendor/teams-engine/crates/calling/src/lib.rs`, `vendor/teams-engine/crates/calling/src/call/setup.rs`, `vendor/teams-engine/crates/calling/Cargo.toml`, `Cargo.lock`

**Status:** ready-for-agent

**Upstream commits:**

- `1a7715eb` fix(calling): camera video is encoded on the GPU through VA-API (#372)
- `9cbca026` fix(calling): VA-API hardware video encoding handles padded frames and fallback surface uploads (#702)
- `c8d45759` feat(calling): decode incoming call video on the GPU through VA-API on Linux (#692)
- `1433dfaf` perf(calling): convert incoming I420 and NV12 frames to BGRA without extra copies (#732)
- `c6378470` fix(calling): isolate Linux VA-API DRM probe so broken drivers fall back to software (#894)
- `d61e5885` fix(calling): avoid blocking Tokio workers during VA-API probing and log failure reasons (#909)

- [ ] **Provider** `calling`: the video loopback test passes on a machine without VA-API (software path).
- [ ] The **Hub**'s remote video tiles still receive BGRA frames from the Teams Org **Provider**; red test first at the Teams **Provider** seam if the frame type the **Provider** hands over changes.
- [ ] Every upstream commit listed here is in the tree as one cherry-pick with paths under `vendor/teams-engine`, the upstream subject kept and an `Upstream: <sha>` trailer; its own tests run and pass in our tree (**Provider** seam: the `calling` / `session` / `chatsvc` crate tests).
- [ ] Each listed commit's ledger row says `taken`, `adapted` (what changed) or `skipped` (why).
- [ ] Our local engine behaviour stays green: ScreenViewer modalities, screen line stays one line, Personal signalling, ring and cancel, Transcript tap.
- [ ] `./scripts/quality-gate.sh` and `./scripts/check-agent-guardrails.sh` green.
