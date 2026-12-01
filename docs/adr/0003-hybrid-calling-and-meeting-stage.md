# Hybrid Calling and Embedded MeetingStage

xbabel uses a hybrid media architecture: native Rust WebRTC/RTP for Microsoft Teams Org calls and SIP/VoIP telephony, paired with an isolated embedded Chromium-based `MeetingStage` inside the Hub for Google Meet, Zoom, Jitsi, Nextcloud Talk, BigBlueButton, and Teams Personal fallback.

## Considered Options

- **100% native WebRTC for every meeting platform**: rejected because Google Meet and Zoom lack stable public client protocols, and re-implementing E2EE/breakouts/lobby across Jitsi, Talk, and BBB delays the daily driver by months.
- **External browser launch only**: rejected because jumping out to browser tabs breaks the unified Hub experience and device/mute focus.

## Consequences

Spike A (`spikes/wayland-stage`) must validate embedding or docking a Chromium-based MeetingStage cleanly alongside GPUI on Linux/Wayland (avoiding WebKitGTK's WebRTC limitations).

Teams Org call media does not start as a native stack. ADR-0006 keeps that media in the existing Teams Session until a native stack exists. Non-Teams meetings still use the MeetingStage.

## Validation

Validated on Linux/Wayland (Hyprland) via Spike A (archived on branch `spike/wayland-stage`, commit `307319a`): GPUI (`gpui-kit`) paired with an isolated Chromium `--app` process per partition (`--user-data-dir`, `--remote-debugging-port`, `--class=xbabel-stage-<partition>`, `--ozone-platform-hint=auto`, `--enable-features=WebRTCPipeWireCapturer`) handles Jitsi, Google Meet, Wayland PipeWire screen sharing, profile isolation, and live CDP navigation/mute control cleanly.
