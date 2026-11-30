# Hybrid Calling and Embedded MeetingStage

xbabel uses a hybrid media architecture: native Rust WebRTC/RTP for Microsoft Teams Org calls and SIP/VoIP telephony, paired with an isolated embedded Chromium-based `MeetingStage` inside the Hub for Google Meet, Zoom, Jitsi, Nextcloud Talk, BigBlueButton, and Teams Personal fallback.

## Considered Options

- **100% native WebRTC for every meeting platform**: rejected because Google Meet and Zoom lack stable public client protocols, and re-implementing E2EE/breakouts/lobby across Jitsi, Talk, and BBB delays the daily driver by months.
- **External browser launch only**: rejected because jumping out to browser tabs breaks the unified Hub experience and device/mute focus.

## Consequences

Spike A (`spikes/wayland-stage`) must validate embedding or docking a Chromium-based MeetingStage cleanly alongside GPUI on Linux/Wayland (avoiding WebKitGTK's WebRTC limitations).
