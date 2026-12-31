# 12: The video engine hangs on Radeon 780M

**What to build:** Find out why the DMA-BUF screen share test hangs the video engine of an AMD Phoenix GPU, and keep a screen share in a **Call** from doing the same. See [spec](../spec.md) and ticket [09](09-vaapi-video.md).

**Blocked by:** None (can start immediately)

**Touches:** not known yet; probably `vendor/teams-engine/vendor/webrtc-sys/src/vaapi/`

**Status:** ready-for-agent

- [ ] Counter-test on a commit before PR #107, on the same machine, with open work saved first: does the hang come back?
- [ ] `pipewire_dmabuf` alone, without `dmabuf_loopback` before it: green or red?
- [ ] **Manual:** the owner shares a screen in a Teams Org **Call** on this machine and reads the kernel log afterwards.
- [ ] A decision, noted here: repair, report to Mesa or the kernel, or software video on this GPU.

## Comments

- 2026-12-29 (agent): Seen once in the full test run for PR #107. `calling --test dmabuf_loopback` aborted (SIGABRT, «amdgpu: The CS has cancelled because the context is lost. This context is guilty of a hard recovery»). Kernel log at 22:39:20: `ring vcn_unified_0 timeout`, process `dmabuf_loopback`, then `Ring vcn_unified_0 reset succeeded`. Right after it, two tests of `pipewire_dmabuf` failed because the encoder returned -1 instead of 1 (`linear_vpp_and_to_i420_failure_drops_single_frame_without_software_fallback`, `pipewire_dmabuf_stream_live_negotiation_and_fallback`). Probably a consequence, not proven.
- Machine: Radeon 780M (Phoenix1), Mesa 26.3.3, kernel 7.4.0-6-cachyos, load above 50 during the run. PR #107 changes no file of the encoder or the DMA-BUF path. There was no counter-test.
- 2026-12-30 (agent): It came back in the next full run of the `calling` tests, on the branch of the second upstream wave, without the owner being asked first (a mistake of the agent). The same test aborted (`vaapi_h264_encoder_native_info_before_init_and_runtime_vpp_failure_handling` in `dmabuf_loopback`), with the same kernel lines at 01:17:55 and a successful ring reset; the same two `pipewire_dmabuf` tests failed after it. So the hang repeats on this machine. Until it is understood, run `calling` here with `--lib` and the other test files by name, not as a whole.
- 2026-12-31 (owner): an agent may run `dmabuf_loopback` and `pipewire_dmabuf` on this machine at any time to find the cause. The box with a real screen share stays with the owner.
