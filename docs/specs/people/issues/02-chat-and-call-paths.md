# 02: Chat and call paths on the person card

**What to build:** The person card, opened from **Personen**, a 1:1 **Conversation**, a **Call**, or a **MeetingStage** **Participant**, offers a button for each way to reach that **Person**. A button is labeled with the **Account**'s **Hub** name or with the phone number. One chat path opens that 1:1 and switches to Chats, focusing the **Conversation** that already exists on that **Account**. A call path switches to Calls and places the **Call**: audio and video when the **Account** can do both, audio only for SIP. Several paths sit side by side. No path means no button. An **Account** that cannot place a **Call** shows the existing unavailable message.

**Blocked by:** 01 — Personen list and person card.

**Touches:** `crates/xbabel-app/src/controller/people.rs`, `crates/xbabel-app/src/controller/chats.rs`, `crates/xbabel-app/src/ui_people.rs`

**Status:** ready-for-agent

- [ ] The **Hub** shows the same path buttons on the person card from **Personen**, a 1:1 **Conversation**, a **Call**, and a **MeetingStage** **Participant**.
- [ ] One existing 1:1 opens that **Conversation** and switches to Chats. A second **Conversation** on that **Account** is not started.
- [ ] A call button switches to Calls. SIP offers audio only. An **Account** that can do video offers audio and video. An **Account** that cannot call shows the existing unavailable message and does not dial.
- [ ] Several paths are separate buttons. A **Person** with no path has no chat or call button. The mail list on the card stays as it was.
- [ ] Headless test on `HubController`. The test does not open a browser or place a live **Call**.
