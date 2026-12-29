# 12: The video engine hangs on Radeon 780M

**What to build:** Find out why the DMA-BUF screen share test hangs the video engine of an AMD Phoenix GPU, and keep a screen share in a **Call** from doing the same. See [spec](../spec.md) and ticket [09](09-vaapi-video.md).

**Blocked by:** None (can start immediately)

**Touches:** not known yet; probably `vendor/teams-engine/vendor/webrtc-sys/src/vaapi/`

**Status:** needs-triage

- [ ] Counter-test on a commit before PR #107, on the same machine, with open work saved first: does the hang come back?
- [ ] `pipewire_dmabuf` alone, without `dmabuf_loopback` before it: green or red?
- [ ] **Manual:** the owner shares a screen in a Teams Org **Call** on this machine and reads the kernel log afterwards.
- [ ] A decision, noted here: repair, report to Mesa or the kernel, or software video on this GPU.

## Comments

- 2026-12-29 (agent): Seen once in the full test run for PR #107. `calling --test dmabuf_loopback` aborted (SIGABRT, «amdgpu: The CS has cancelled because the context is lost. This context is guilty of a hard recovery»). Kernel log at 22:39:20: `ring vcn_unified_0 timeout`, process `dmabuf_loopback`, then `Ring vcn_unified_0 reset succeeded`. Right after it, two tests of `pipewire_dmabuf` failed because the encoder returned -1 instead of 1 (`linear_vpp_and_to_i420_failure_drops_single_frame_without_software_fallback`, `pipewire_dmabuf_stream_live_negotiation_and_fallback`). Probably a consequence, not proven.
- Machine: Radeon 780M (Phoenix1), Mesa 26.3.3, kernel 7.4.0-6-cachyos, load above 50 during the run. PR #107 changes no file of the encoder or the DMA-BUF path. There was no counter-test.
