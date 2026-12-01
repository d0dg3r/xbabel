# xbabel

xbabel is a focused desktop communication and calendar hub that unites work and personal accounts for chat, telephony, video meetings, and scheduling without turning into a catch-all consumer messenger.

## Language

### Core Identity & Multi-Account Model

**Hub**:
The unified desktop application surface combining **CalendarSource** schedules, **Conversation** threads, native **Call** sessions, and **MeetingStage** rooms.
_Avoid_: Super-app, universal messenger, workspace

**Provider**:
A communication or calendar integration implementing xbabel's capability contracts, either compiled natively in Rust or connected as an out-of-process IPC plugin.
_Avoid_: Adapter, connector, driver, integration

**Account**:
A single configured user identity on a **Provider** (such as a Microsoft Teams org tenant, a personal Microsoft account, a Google account, or a SIP extension) running concurrently in isolation.
_Avoid_: Profile, tenant, login, credential

**Context**:
A user-facing grouping and filter mode (**Work**, **Personal**, or **All**) assigned to each **Account** and **CalendarSource**, governing notification quiet hours and visual badges.
_Avoid_: Workspace, mode, profile

**Session**:
The live runtime authentication state for an **Account**—either an active browser/WebView session without stored tokens on disk (Teams) or an OS-keyring-backed credential handle (Google, CalDAV, SIP, Slack, Matrix).
_Avoid_: Token, cookie jar, login state

### Chat, Calls & Meetings

**Conversation**:
A 1:1 or group chat belonging to a specific **Account**, displayed with its account badge inside either a filtered **Context** view or a unified inbox.
_Avoid_: Room, DM, channel, thread (when referring to the top-level entity)

**Call**:
A 1:1 real-time audio/video session on a Teams Org **Account**, or a telephony session (SIP/VoIP), owned by the **Hub** and distinct from a **MeetingStage**.
_Avoid_: Web meeting, conference tab

**MeetingStage**:
An isolated, embedded web-based meeting surface hosted inside the **Hub** for browser-native video platforms (Google Meet, Zoom, Jitsi, Nextcloud Talk, BigBlueButton, and Teams Personal fallback).
_Avoid_: Browser tab, popup, iframe, external browser

### Calendar & Scheduling

**CalendarSource**:
A toggleable, color-coded external schedule feed exposed by an **Account** (Outlook/Teams, Google Calendar, CalDAV/iCloud, or read-only ICS), carrying its own read/write capability.
_Avoid_: Calendar provider, feed

**UnifiedEvent**:
A deduplicated calendar entry produced by merging matching records across one or more **CalendarSource**s (via iCal UID or join URL), enriched with Smart-Join **MeetingPlatform** detection.
_Avoid_: Appointment, meeting item, merged invite

### Agent & Intelligence

**DraftProposal**:
A read-derived reply, emoji reaction, or scheduling suggestion produced by an AI agent over the local MCP server that always requires explicit human confirmation before sending.
_Avoid_: Auto-reply, bot message, autonomous action
