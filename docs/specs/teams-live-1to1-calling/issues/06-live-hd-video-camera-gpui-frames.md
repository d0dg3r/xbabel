# 06: Live HD Video, Camera Controls & Leak-Free GPUI Frame Rendering

**What to build:** Users can toggle their camera, choose a camera device, see a mirrored self-view PiP, and view remote HD **Participant** video rendered smoothly in GPUI without GPU texture memory leaks.

**Blocked by:** 04: Async Calling Seam, Live Org 1:1 Audio Call & Incoming Ring Banner

**Status:** ready-for-agent

- [ ] Provider (`xbabel-teams`): Streams raw BGRA `VideoPicture` frames from `calling`'s `VideoHub` across the `xbabel-core` seam, handles camera device enumeration, camera start/stop renegotiation, and `VideoStopped` events.
- [ ] Hub (`HubController` / Hub UI): Call controls provide camera on/off toggle and camera device picker; active **Call** media stage displays remote HD **Participant** tiles and a mirrored self-view PiP when the local camera is enabled.
- [ ] Frame Lifecycle (`CallPictures` in `xbabel-app`): Converting BGRA frames to GPUI `RenderImage` always invokes the image-drop hook (`cx.drop_image`) for superseded frames, on `VideoStopped`, and on hangup; camera frames expire after 2.5 s while `VideoKey::Screen` stays persistent across static frames.
- [ ] Headless test at the `xbabel-teams` Provider seam, the `HubController` / Hub UI seam, and the `CallPictures` seam.
