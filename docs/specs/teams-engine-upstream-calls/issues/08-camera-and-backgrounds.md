# 08: Camera devices and backgrounds

**What to build:** The camera menu on Linux shows only usable cameras with whole names; BGRA cameras such as OBS open on macOS and hung or silent cameras stop; macOS cameras run at the picked frame rate; Windows cameras open on the first try and the yellow capture border no longer flashes. Camera backgrounds are covered from the first frame with fewer halos and no flicker where the picture holds still; a background picture with a wrong extension is applied; backgrounds are composed on the GPU on Linux and segmentation uses GPU or NPU where available. The screen does not dim or lock during a **Call** on GNOME. See [spec](../spec.md).

**Blocked by:** 03

**Touches:** `vendor/teams-engine/crates/calling/src/camera.rs`, `vendor/teams-engine/crates/calling/src/capture.rs`, `vendor/teams-engine/crates/calling/src/blur.rs`, `vendor/teams-engine/crates/calling/src/matte.rs`, `vendor/teams-engine/crates/calling/src/background.rs`, `vendor/teams-engine/crates/calling/src/effects.rs`, `vendor/teams-engine/crates/calling/src/composite.rs`, `vendor/teams-engine/crates/calling/src/awake.rs`, `vendor/teams-engine/crates/calling/src/gpu_effects/`, `vendor/teams-engine/crates/calling/src/segmentation/`, `vendor/teams-engine/crates/calling/src/video_send.rs`, `vendor/teams-engine/crates/calling/src/control.rs`, `vendor/teams-engine/crates/calling/src/engine.rs`, `vendor/teams-engine/crates/calling/src/notices.rs`, `vendor/teams-engine/crates/calling/src/lib.rs`, `vendor/teams-engine/crates/calling/src/call/commands.rs`, `vendor/teams-engine/crates/calling/src/call/mod.rs`, `vendor/teams-engine/crates/calling/src/call/escalation.rs`, `vendor/teams-engine/crates/calling/src/call/setup.rs`, `vendor/teams-engine/crates/calling/Cargo.toml`, `vendor/teams-engine/vendor/webrtc-sys/src/mf/mf_h264_encoder_impl.*`, `Cargo.lock`

**Status:** done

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

- [x] The OpenVINO device override from `69e6530f` reads an `XBABEL_`-prefixed variable; the ADR-0021 name guardrail stays green.
- [x] New engine dependencies (`wgpu`, `pollster`, `zbus`) are in `Cargo.lock`, and `--locked` builds and the release build pass.
- [x] Teams Org **Provider**: the **Hub**'s camera list still comes from the engine's device list; a red test first at the Teams **Provider** seam if the device list type changes.
- [x] Windows- and macOS-only commits are taken as they are; their ledger rows say `taken (not built here)`.
- [x] Every upstream commit listed here is in the tree as one cherry-pick with paths under `vendor/teams-engine`, the upstream subject kept and an `Upstream: <sha>` trailer; its own tests run and pass in our tree (**Provider** seam: the `calling` / `session` / `chatsvc` crate tests).
- [x] Each listed commit's ledger row says `taken`, `adapted` (what changed) or `skipped` (why).
- [x] Our local engine behaviour stays green: ScreenViewer modalities, screen line stays one line, Personal signalling, ring and cancel, Transcript tap.
- [x] `./scripts/quality-gate.sh` and `./scripts/check-agent-guardrails.sh` green.

## Comments

- 11 upstream commits in upstream order, each one commit with its upstream subject, author and an `Upstream:` trailer. 8 applied clean (`taken`; `26849a7e` and `5bd7df1e` are `taken (not built here)`), 3 `adapted`: `5605189c` (`PATCH.md` row merged by hand), `34be020b` (`take_background` written for our command queue without the `seen` queue of `c5f12565`, ticket 06), `69e6530f` (`XBABEL_OPENVINO_DEVICE`, `Cargo.toml` by hand).
- Each commit with new tests had them red against our tree first (one runtime failure for `b7ad265c`, compile failures for the rest); all 643 `calling` lib tests pass. The GPU compositing tests also pass on this machine's GPU with `CALLING_GPU_REQUIRED=1`.
- New dependencies: `zbus` 5.19, `wgpu` 29.0.4 and `pollster` 0.2.5, all already in the lockfile through GPUI and other crates, so there is one `wgpu`. `ort` gains its execution provider features (`ort-sys` now lists `glob`).
- `CameraDevice` still has `key` and `name`, so the Teams Org **Provider**'s camera list mapping is unchanged and needed no new test.
- Ticket 06: when it takes `c5f12565`, `CallControl::take_background` must move to the `seen` queue and get back the two `silence_waits` asserts in its third test.
