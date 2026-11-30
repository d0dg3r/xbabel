# 04: Smart-Join, Isolated Chromium MeetingStage & Pre-Join Reminders

**What to build:** Productize Spike A into `xbabel-stage` so clicking Join on any **`UnifiedEvent`** launches or focuses an isolated Chromium **`MeetingStage`** in the event **Context**'s profile, displays an in-Hub active-stage bar (title, timer, CDP mute toggle, leave), and triggers 5-minute pre-join banners and desktop notifications gated by **Context** quiet hours.

**Blocked by:** 01, 03

**Status:** ready-for-agent

- [ ] Smart-Join renders direct Join buttons for Teams, Google Meet, Jitsi, Zoom, Nextcloud Talk, BigBlueButton, and SIP links on **`UnifiedEvent`**s (routing Teams to **`MeetingStage`** in the matching Teams profile during Feature #1).
- [ ] Active-stage bar in the **Hub** shows current meeting title, elapsed call duration, working CDP mute toggle, and Leave button that cleanly terminates the stage process.
- [ ] Pre-join scheduler triggers an in-app banner and desktop notification 5 minutes before upcoming meetings unless suppressed by the event **Context**'s quiet hours.
- [ ] CDP HTTP and WebSocket tests verify `Content-Length` keep-alive reads, navigate/mute commands, and child cleanup against local test servers.
