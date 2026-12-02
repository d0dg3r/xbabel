# 04: Async Calling Seam, Live Org 1:1 Audio Call & Incoming Ring Banner

**What to build:** Users can place and receive live Org 1:1 **Call**s (and compatible group and scheduled meeting **Call**s) with audio or video start, toggle Mute/Unmute accurately, respond to a Quiet-Hours-aware incoming ring banner, and navigate other **Hub** pages with a compact active-**Call** bar.

**Blocked by:** 01: Live Teams Sessions, Tokio Runtime Bridge & Persistent Sign-In

**Status:** ready-for-agent

- [ ] Provider (`xbabel-core` & `xbabel-teams`): Framework-free Command/Event calling seam carries dialing/ringing progress, Audio and Video call start, incoming ring events, server-synchronized mute/unmute, hangup, and mid-call renegotiation; `xbabel-teams` bridges live `calling::CallEngine` (`CallSpec::People`, group/meeting joins, `accept_ring`, `decline_ring`) without modifying `calling`.
- [ ] Hub (`HubController` / Hub UI): Direct **Anrufen** (Audio, camera off) and **Video** (camera on) actions on Org **DirectoryPerson** hits and 1:1 **Conversation** headers resolve the 1:1 **Conversation** and dial; Mute/Unmute toggles both directions and reflects server-forced mute.
- [ ] Hub (`HubController` / Hub UI): Incoming Org **Call**s display a top banner with caller identity, audio/video indicator, **Annehmen (Audio)**, **Annehmen (Video)**, and **Ablehnen**; quiet hours suppress only ring sound and desktop notification while keeping the banner visible; accepting on a busy **Account** ends the active **Call** first while rejecting leaves it running and the other **Account** is unaffected.
- [ ] Hub (`HubController` / Hub UI): Navigating to `Today`, `Kalender`, `Chats`, or `Settings` during an active **Call** displays the compact active-**Call** top bar with **Zurück zum Call**, Mute/Unmute, and **Auflegen**; non-Teams platforms and Personal meetings continue to open **MeetingStage**.
- [ ] Headless test at the `xbabel-teams` Provider seam and the `HubController` / Hub UI seam.
