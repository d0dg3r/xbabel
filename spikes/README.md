# Prototype Spikes

Throwaway technical spikes created with `/prototype` before locking down Milestone 1 specs. Excluded from the main Cargo workspace (`exclude = ["spikes/*"]`).

## Milestone 1 Spikes

1. **Spike A — `spikes/wayland-stage` (Validated on `spike/wayland-stage`)**
   Validated hosting an isolated Chromium-based `--app` `MeetingStage` (Jitsi, Google Meet, PipeWire screen sharing, per-partition `--user-data-dir`, and live CDP control) alongside GPUI on Linux/Wayland (Hyprland). See [ADR-0003](../docs/adr/0003-hybrid-calling-and-meeting-stage.md).
2. **Spike B — `spikes/teams-dual-session` (Next)**
   Validate running two concurrent isolated Microsoft Teams browser/WebView sessions (one corporate/org tenant + one personal `teams.live.com` account) in a single process model without restarts or on-disk token persistence.
