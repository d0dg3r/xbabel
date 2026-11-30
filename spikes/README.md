# Prototype Spikes

Throwaway technical spikes created with `/prototype` before locking down Milestone 1 specs. Excluded from the main Cargo workspace (`exclude = ["spikes/*"]`).

## Milestone 1 Spikes

1. **Spike A — `spikes/wayland-stage` (Validated on `spike/wayland-stage`)**
   Validated hosting an isolated Chromium-based `--app` `MeetingStage` (Jitsi, Google Meet, PipeWire screen sharing, per-partition `--user-data-dir`, and live CDP control) alongside GPUI on Linux/Wayland (Hyprland). See [ADR-0003](../docs/adr/0003-hybrid-calling-and-meeting-stage.md).
2. **Spike B — `spikes/teams-dual-session` (Validated on `spike/teams-dual-session`)**
   Validated concurrent isolated Microsoft Teams sessions (Org `https://teams.cloud.microsoft/` + Personal `https://teams.live.com/v2/`) in a single GPUI controller without restarts or on-disk token persistence; confirmed both use Teams v2 `react-web-client`, MSAL `localStorage`, and `msal.cache.encryption`. See [ADR-0004](../docs/adr/0004-multi-account-contexts-and-auth.md).
