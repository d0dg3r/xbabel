# Feature Spec: Teams Chat & Calls

**Status:** done

## Problem Statement

The Hub already shows calendars and meeting join, but the Chats and Calls rail is still a placeholder. Daily Teams conversations and 1:1 Org calls stay in a separate Teams window, so work and personal accounts, unread state, and quiet hours are split from the rest of the Hub.

## Solution

Activate Chats and Calls in the Hub for the two concurrent Teams **Account**s. **Conversation**s are 1:1 and group chats. Org **Call**s are 1:1, with the Hub showing state, controls, and video. Both chat and Org call media go through that **Account**'s existing Chromium **Session** (ADR-0006). Scheduled joins stay on the **MeetingStage**, reusing the same **Session** when the target is Teams. The **Context** filter, account badges, and quiet hours match the calendar.

## User Stories

1. As a user, I want the Chats section to list **Conversation**s from both Teams **Account**s with an account badge, so that work and personal chats sit in one inbox.
2. As a user, I want the **Context** filter (All, Work, Personal) to hide **Conversation**s outside the selected **Context**, so that the inbox matches the calendar.
3. As a user, I want the list to show title, unread count, and the latest line from the local cache as soon as the Hub opens, so that I can see chats offline.
4. As a user, I want channels and meeting chats left out of the list, so that the inbox stays conversations only.
5. As a user, I want bots that Teams shows as a 1:1 or group chat to remain in the list, so that the Hub matches the Teams chat list.
6. As a user, I want to start a missing Teams **Session** from Chats or Calls the same way the existing Teams sign-in works, so that I do not have to hunt through Settings first.
7. As a user, I want opening a **Conversation** to show the latest page of messages once its **Session** is up, so that I can read the thread in the Hub.
8. As a user, I want the cached list to stay visible when the **Session** is down, and history to wait until it is up, so that an offline Hub does not look empty or stuck.
9. As a user, I want to send plain text in an open **Conversation** while its **Session** is on the Teams client, so that I can reply without leaving the Hub.
10. As a user, I want a failed send to leave the cached list in place and show the error, so that a down **Session** does not wipe the inbox.
11. As a user, I want opening a **Conversation** to mark it read once the **Session** is up, so that the unread badge clears when I have seen it.
12. As a user, I want a new message to raise the unread count even during quiet hours, so that I still see what arrived.
13. As a user, I want message sound and desktop notification to follow that **Context**'s quiet hours, so that after-hours work chats stay quiet while the badge remains.
14. As a user, I want **PresenceStatus** for an **Account**, and on its **Conversation**s, when that **Session** is up, so that I can see who is available.
15. As a user, I want presence to stay on the last cached value when the **Session** is down, so that the list does not pretend to be live.
16. As a user, I want a call action only on a 1:1 **Conversation** of a Teams Org **Account**, so that group chats stay text and Personal stays on the web client.
17. As a user, I want no number pad and no PSTN dialing, so that a **Call** always targets the other person in that 1:1 **Conversation**.
18. As a user, I want an outgoing **Call** to switch the Hub to Calls and show that **Session**'s video while connected, so that the picture is in the Hub.
19. As a user, I want an incoming **Call** to show a Hub banner even during quiet hours, so that I can still answer.
20. As a user, I want quiet hours to suppress only the ring sound and the desktop notification, so that the banner remains.
21. As a user, I want Answer and Reject while a **Call** is ringing, so that I can take or refuse it from the Hub.
22. As a user, I want microphone mute and hangup while a **Call** is connected, so that the Hub controls the **Session**.
23. As a user, I want at most one **Call** per **Account**, and no second Hub banner when another ring arrives during a connected **Call**, so that the rail stays on the call I am already in.
24. As a user, I want a Teams meeting join to borrow that **Account**'s **Session** and appear as a **MeetingStage** when no **Call** is connected, so that I still join from the calendar.
25. As a user, I want a connected **Call** to block a Teams meeting join on the same **Account** until I hang up, so that the **Session** is not pulled out of the call.
26. As a user, I want history, send, and placing a **Call** on that **Account** to wait while a meeting is borrowing the **Session**, with the cached list still visible, so that the meeting keeps the only process.
27. As a user, I want an incoming **Call** during that borrow to appear in the **MeetingStage** rather than as a second Hub banner, so that there is still one surface for the **Account**.
28. As a user, I want leaving the borrowed **MeetingStage** to return that **Session** to the Teams client and make history and send live again, so that chat resumes without a second sign-in.
29. As a user, I want the Personal **Account** to follow the same borrow rule and to expose chat without a native **Call**, so that personal meetings and personal chats share one **Session**.
30. As a user, I want the other **Account** to keep chat, and Org calls where it has them, while one **Account**'s **Session** is in a call or a meeting, so that work and personal stay side by side.
31. As a user, I want the command palette to keep searching **UnifiedEvent**s only, so that chat does not change keyboard search.

## Implementation Decisions

- **Contracts**: `ChatProvider` gains the latest message page, plain-text send, and mark-read, beside the existing conversation list and **Session** health. `CallProvider` gains place, answer, reject, and hangup beside the existing state and mute. Mute is the microphone. `PresenceProvider` stays read-only. A **Conversation** summary carries title, unread count, and the latest line.
- **Teams adapter**: The Org and Personal adapters talk to the live Chromium **Session** over CDP. Tokens stay in the page. Graph remains the calendar path.
- **One Session per Account**: The shared profile lock stays. The **Session** is in exactly one use: Teams client, connected **Call**, or borrowed **MeetingStage**. A Teams meeting join reuses that **Session** instead of starting another process. Non-Teams meetings keep their own **MeetingStage** partition.
- **Cache**: SQLite stores **Conversation** summaries so the list renders offline. Message bodies are not cached. Presence keeps its last value when the **Session** is down.
- **Hub coordination**: The app shell replaces the Chats and Calls placeholders, starts a missing **Session** from those sections, switches to Calls when a **Call** connects, and shows the **Session** surface there for video. Banners and desktop notifications go through the existing quiet-hour rules per **Context**.
- **Errors**: A provider error surfaces in the section that triggered it. The cached list stays.

## Testing Decisions

Tests hit public behavior through fakes. They do not open a browser, parse Teams DOM, or store tokens on disk.

1. **Hub seam**: A headless hub, with fake `ChatProvider`, `CallProvider`, and `PresenceProvider`, covers the cached list, **Context** filter, session-required history and send, mark-read, 1:1 call gating, call transitions (ring, answer, reject, mute, hangup), the single-call rule, quiet-hour notification gating, and the borrow rules (call blocks a Teams join, a meeting pauses chat and outbound calls, leave restores the Teams client, the other **Account** is untouched).
2. **Session seam**: The Teams adapter is tested against a loopback CDP server, in the same style as the existing dual-**Session** tests. It lists chats, returns the latest page, sends text, marks read, reads presence, and drives answer, reject, mute, and hangup. A recording process spawner stands in for Chromium.

## Out of Scope

- Native WebRTC or RTP for Teams (ADR-0003 remains the later target; ADR-0006 is the current path).
- SIP/VoIP, system tray, and global hotkeys (Milestone 2).
- Slack, Matrix, and IPC plugins (Milestone 3).
- Teams channels, meeting chats, file attachments, reactions, edits, and threaded replies.
- Group calls, PSTN, a dial pad, camera toggle, and setting presence.
- Command-palette search over **Conversation**s.
- Agent drafts and sending without a person (Milestone 4).
- Email clients (ADR-0039). Consumer messengers are not banned by brand; admission follows ADR-0039.

## Further Notes

- ADR-0006 records why chat and Org **Call** media stay in the **Session**. ADR-0004 still forbids Teams tokens on plain disk. ADR-0003 still routes non-Teams meetings, and Teams Personal meetings, to a **MeetingStage**.
- The glossary defines **Conversation** as a 1:1 or group chat, and **Call** as a Hub-owned 1:1 on a Teams Org **Account** (or later SIP), distinct from a **MeetingStage**.
