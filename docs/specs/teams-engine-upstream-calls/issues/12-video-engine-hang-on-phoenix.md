# 12: The video engine hangs on Radeon 780M

**What to build:** Find out why the DMA-BUF screen share test hangs the video engine of an AMD Phoenix GPU, and keep a screen share in a **Call** from doing the same. See [spec](../spec.md) and ticket [09](09-vaapi-video.md).

**Blocked by:** None (can start immediately)

**Touches:** `vendor/teams-engine/vendor/webrtc-sys/src/vaapi_probe.{rs,cpp}`, `src/vaapi/vaapi_display_drm.cpp`, the two GPU tests of `calling`

**Status:** ready-for-human

- [x] Counter-test without our code instead of on an older commit: [vcn-hang-repro.c](../vcn-hang-repro.c) uses libavcodec only and hangs 4 of 4 times. PR #107 is not the cause.
- [x] `pipewire_dmabuf` alone, without `dmabuf_loopback` before it: red, and for another reason. Its picture was 128×96; this encoder takes 128×128 and up.
- [ ] **Manual:** the owner shares a screen in a Teams Org **Call** on this machine and reads the kernel log afterwards.
- [x] A decision, noted here: software encoding on this GPU, and a report to Mesa (the owner sends it).

## Comments

- 2026-12-29 (agent): Seen once in the full test run for PR #107. `calling --test dmabuf_loopback` aborted (SIGABRT, «amdgpu: The CS has cancelled because the context is lost. This context is guilty of a hard recovery»). Kernel log at 22:39:20: `ring vcn_unified_0 timeout`, process `dmabuf_loopback`, then `Ring vcn_unified_0 reset succeeded`. Right after it, two tests of `pipewire_dmabuf` failed because the encoder returned -1 instead of 1 (`linear_vpp_and_to_i420_failure_drops_single_frame_without_software_fallback`, `pipewire_dmabuf_stream_live_negotiation_and_fallback`). Probably a consequence, not proven.
- Machine: Radeon 780M (Phoenix1), Mesa 26.3.3, kernel 7.4.0-6-cachyos, load above 50 during the run. PR #107 changes no file of the encoder or the DMA-BUF path. There was no counter-test.
- 2026-12-30 (agent): It came back in the next full run of the `calling` tests, on the branch of the second upstream wave, without the owner being asked first (a mistake of the agent). The same test aborted (`vaapi_h264_encoder_native_info_before_init_and_runtime_vpp_failure_handling` in `dmabuf_loopback`), with the same kernel lines at 01:17:55 and a successful ring reset; the same two `pipewire_dmabuf` tests failed after it. So the hang repeats on this machine. Until it is understood, run `calling` here with `--lib` and the other test files by name, not as a whole.
- 2026-12-31 (owner): an agent may run `dmabuf_loopback` and `pipewire_dmabuf` on this machine at any time to find the cause. The box with a real screen share stays with the owner.
- 2026-12-31 (agent): **Cause.** The video engine hangs when a process closes one H.264 encoder and opens the next while another VA display is open in it. Mesa then aborts the whole process («The CS has cancelled because the context is lost»), so xbabel would end in the middle of a **Call**. The suspect of the first comment is only half of it: the small encoder of `vaapi_h264_encoder_native_info…` ran and closed, and the first frame of the 1080p encoder after it never came back.
- Measured on Mesa 26.3.3, kernel 7.4.0-6-cachyos, linux-firmware 20261224, more than 70 hangs, each followed by a successful ring reset:

  | What ran | Hangs |
  | :--- | :--- |
  | 1080p loopback stream alone | 0 of 1 |
  | small encoder first, then the stream, one after the other | 3 of 3 |
  | the stream first, then the small encoder | 0 of 3 |
  | libavcodec, five random sizes, a display per encoder (as our wrapper does) | 10 of 16 runs |
  | libavcodec, five random sizes, one shared display | 4 of 262 runs |
  | ffmpeg, one process per encoder | 0 of 592 encoders |

  A pause of 60 ms between two encoders, other rate control, no packed headers and `AMD_DEBUG=zerovram` change nothing.
- **Decision.** A shared display makes the hang rare, not impossible, and one hang ends the app. A driver that calls itself `phoenix` therefore does not encode (`encoder_hangs` in `vendor/webrtc-sys/src/vaapi_probe.rs`); sent video goes through the software encoder, and a screen share is copied through the CPU. `LK_VAAPI_ALLOW_HANGING_ENCODER=1` turns the hardware back on, to test a newer Mesa with the program above. Decoding stays on the GPU; it was not part of these measurements.
- `dmabuf_loopback` and `pipewire_dmabuf` skip their encoder parts on this machine now, so `calling` can run as a whole again.
- No report of exactly this sequence was found upstream. The nearest is [drm/amd 3201](https://gitlab.freedesktop.org/drm/amd/-/issues/3201), a `vcn_unified_0` timeout with HEVC and AV1.
