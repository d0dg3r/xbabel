# 07: Live Screen Sharing (Wayland Portal / PipeWire & X11) & Share Layout

**What to build:** Users can share their screen mid-call on Linux Wayland (Portal/PipeWire) or X11 and view remote shared screens large with a compact camera strip above them, without Linux monitor-audio echo.

**Blocked by:** 06: Live HD Video, Camera Controls & Leak-Free GPUI Frame Rendering

**Status:** ready-for-agent

- [ ] Provider (`xbabel-teams`): Checks `SharePicker` (`WAYLAND_DISPLAY`) before enumerating sources so Wayland starts via `SharePicker::Portal` + `StartPortalShare` without prematurely invoking `list_share_sources()`, X11 enumerates via `SharePicker::List`, mid-call start/stop renegotiates cleanly, remote `VideoKey::Screen` is kept separate from **Participant** camera tiles, and Linux `SetShareSound` stays disabled in V1.
- [ ] Hub (`HubController` / Hub UI): Call toolbar exposes screen-share start/stop mid-call; whenever a local or remote screen share is active, the media stage renders the shared screen large with a compact **Participant** camera strip above it.
- [ ] Headless test at the `xbabel-teams` Provider seam and the `HubController` / Hub UI seam.
