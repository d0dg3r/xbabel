# 04: Teams Org 1:1 Call

**What to build:** A **Call** can be placed only to the other person in a 1:1 **Conversation** on a Teams Org **Account**. There is no dial pad and no PSTN. Ringing always shows a Hub banner. The user can answer, reject, mute the microphone, and hang up. A connected **Call** switches the Hub to Calls and shows that **Session**'s video. One **Call** per **Account**. Quiet hours suppress only the ring sound and the desktop notification.

**Blocked by:** 02: Live Conversation List, Presence, and Session Start

**Status:** ready-for-agent

- [ ] The call action appears on Teams Org 1:1 **Conversation**s only. Group chats and the Personal **Account** have none.
- [ ] An incoming **Call** always shows a Hub banner. Quiet hours suppress the sound and the desktop notification.
- [ ] While ringing, the Hub can answer or reject. While connected, it can mute the microphone and hang up, and Calls shows the **Session** video.
- [ ] A second ring on an **Account** that already has a connected **Call** does not get its own Hub banner.
- [ ] Hub tests use a fake `CallProvider`. The Teams adapter proves answer, reject, mute, and hangup against loopback CDP, with no browser and no tokens on disk.
