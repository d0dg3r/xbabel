# 08: Camera devices and backgrounds

**What to build:** The camera menu on Linux shows only usable cameras with whole names; BGRA cameras such as OBS open on macOS and hung or silent cameras stop; macOS cameras run at the picked frame rate; Windows cameras open on the first try and the yellow capture border no longer flashes. Camera backgrounds are covered from the first frame with fewer halos and no flicker where the picture holds still; a background picture with a wrong extension is applied; backgrounds are composed on the GPU on Linux and segmentation uses GPU or NPU where available. The screen does not dim or lock during a **Call** on GNOME. See [spec](../spec.md).

**Blocked by:** 03

**Touches:** `vendor/teams-engine/crates/calling/src/camera.rs`, `vendor/teams-engine/crates/calling/src/capture.rs`, `vendor/teams-engine/crates/calling/src/blur.rs`, `vendor/teams-engine/crates/calling/src/matte.rs`, `vendor/teams-engine/crates/calling/src/background.rs`, `vendor/teams-engine/crates/calling/src/effects.rs`, `vendor/teams-engine/crates/calling/src/composite.rs`, `vendor/teams-engine/crates/calling/src/awake.rs`, `vendor/teams-engine/crates/calling/src/gpu_effects/`, `vendor/teams-engine/crates/calling/src/segmentation/`, `vendor/teams-engine/crates/calling/src/video_send.rs`, `vendor/teams-engine/crates/calling/src/control.rs`, `vendor/teams-engine/crates/calling/src/engine.rs`, `vendor/teams-engine/crates/calling/src/notices.rs`, `vendor/teams-engine/crates/calling/src/lib.rs`, `vendor/teams-engine/crates/calling/src/call/commands.rs`, `vendor/teams-engine/crates/calling/src/call/mod.rs`, `vendor/teams-engine/crates/calling/src/call/escalation.rs`, `vendor/teams-engine/crates/calling/src/call/setup.rs`, `vendor/teams-engine/crates/calling/Cargo.toml`, `vendor/teams-engine/vendor/webrtc-sys/src/mf/mf_h264_encoder_impl.*`, `Cargo.lock`

**Status:** ready-for-agent

**Upstream commits:**

- `b7ad265c` fix(calls): a background picture saved with the wrong extension is applied (#279)
- `ed399f37` fix(calling): open BGRA cameras such as OBS on macOS and stop hung or silent cameras (#205)
- `26849a7e` fix(calling): macOS cameras run at the picked frame rate (#328)
- `136d7b46` fix(calls): on Linux the camera menu shows only usable cameras with whole names (#373)
- `5605189c` fix(calling): cameras on Windows open on the first try instead of after about 10 seconds (#671)
- `5bd7df1e` fix(calls): the yellow capture border on Windows no longer flashes during a call (#451)
- `5aa00f8f` fix(calls): background mask stops flickering where the picture holds still (#517)
- `34be020b` fix(calls): keep camera backgrounds covered at startup and reduce halos (#713)
- `59c06672` fix(calls): the screen no longer dims or locks during a call on GNOME (#293)
- `67e76e12` perf(calling): camera backgrounds are composed on the GPU on Linux (#371)
- `69e6530f` feat(calling): accelerate camera background segmentation on Linux GPU and NPU (#903)

- [ ] The OpenVINO device override from `69e6530f` reads an `XBABEL_`-prefixed variable; the ADR-0021 name guardrail stays green.
- [ ] New engine dependencies (`wgpu`, `pollster`, `zbus`) are in `Cargo.lock`, and `--locked` builds and the release build pass.
- [ ] Teams Org **Provider**: the **Hub**'s camera list still comes from the engine's device list; a red test first at the Teams **Provider** seam if the device list type changes.
- [ ] Windows- and macOS-only commits are taken as they are; their ledger rows say `taken (not built here)`.
- [ ] Every upstream commit listed here is in the tree as one cherry-pick with paths under `vendor/teams-engine`, the upstream subject kept and an `Upstream: <sha>` trailer; its own tests run and pass in our tree (**Provider** seam: the `calling` / `session` / `chatsvc` crate tests).
- [ ] Each listed commit's ledger row says `taken`, `adapted` (what changed) or `skipped` (why).
- [ ] Our local engine behaviour stays green: ScreenViewer modalities, screen line stays one line, Personal signalling, ring and cancel, Transcript tap.
- [ ] `./scripts/quality-gate.sh` and `./scripts/check-agent-guardrails.sh` green.
