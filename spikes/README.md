# Prototype Spikes

Throwaway technical spikes created with `/prototype` before locking down Milestone 1 specs. Excluded from the main Cargo workspace (`exclude = ["spikes/*"]`).

## Planned Milestone 1 Spikes

1. **Spike A — `spikes/wayland-stage`**
   Validate hosting or docking an isolated Chromium-based `MeetingStage` (Jitsi & Google Meet audio/video/screenshare) alongside GPUI on Linux/Wayland (and X11), without relying on WebKitGTK.
2. **Spike B — `spikes/teams-dual-session`**
   Validate running two concurrent isolated Microsoft Teams browser/WebView sessions (one corporate/org tenant + one personal `teams.live.com` account) in a single process model without restarts or on-disk token persistence.
