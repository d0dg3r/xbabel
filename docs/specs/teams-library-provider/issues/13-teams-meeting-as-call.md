# 13: Teams-Meeting als Call

**What to build:** Ein geplantes Teams-Meeting auf Org wird ein **Call**. Work nimmt den Org-**Account**, Personal den Personal-**Account**. Ein Personal-Meeting und Meet, Zoom, Jitsi, Talk und BigBlueButton bleiben eine **MeetingStage**.

**Blocked by:** 12

**Status:** ready-for-agent

- [ ] Join eines geplanten Teams-Meetings auf dem Org-**Account** öffnet einen **Call**, keine **MeetingStage**.
- [ ] Ein Work-**UnifiedEvent** nimmt den Org-**Account**, ein Personal-**UnifiedEvent** den Personal-**Account**.
- [ ] Ein Personal-Teams-Meeting bleibt eine **MeetingStage**.
- [ ] Meet, Zoom, Jitsi, Nextcloud Talk und BigBlueButton bleiben eine **MeetingStage**.
- [ ] Headless-Tests decken Routing und die Personal-**MeetingStage**-Grenze ab.
