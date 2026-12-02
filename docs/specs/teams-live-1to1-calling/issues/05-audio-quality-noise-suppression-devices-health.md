# 05: Teams-Grade Audio Quality, Noise Suppression, Device Pickers & CallHealth

**What to build:** Outgoing Org **Call** audio achieves Teams quality with DeepFilterNet3 noise suppression by default, switchable `Auto`/`Low`/`Off` modes, microphone and speaker pickers with manual Linux refresh, and live call-health telemetry.

**Blocked by:** 04: Async Calling Seam, Live Org 1:1 Audio Call & Incoming Ring Banner

**Status:** ready-for-agent

- [ ] Provider (`xbabel-teams`): Maps `MicSettings` (`NoiseSuppression::Auto` DeepFilterNet3 default with automatic fallback, `Low`, `Off`/music mode), audio input/output `DeviceLists`, `SelectInput`/`SelectOutput`/`RefreshDevices`, and `CallHealth` updates across the `xbabel-core` seam.
- [ ] Hub (`HubController` / Hub UI): Call controls expose an audio popover with `Auto` (DeepFilterNet3) / `Low` / `Off` selector, microphone and speaker pickers, and an explicit **Geräte aktualisieren** trigger (also fired on call start and menu open for Linux hotplug).
- [ ] Hub (`HubController` / Hub UI): Call bar displays live `CallHealth` quality level, latency (RTT), and packet loss updates.
- [ ] Headless test at the `xbabel-teams` Provider seam and the `HubController` / Hub UI seam.
