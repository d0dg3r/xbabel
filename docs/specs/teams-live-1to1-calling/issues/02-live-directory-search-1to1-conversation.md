# 02: Live DirectoryPerson Search, 1:1 Conversation & Toolbar Dropdown (Org & Personal)

**What to build:** Users search **DirectoryPerson**s live across Org and Personal from a compact dropdown in the Call toolbar (and Chats), open or create real 1:1 **Conversation**s, read and send live Personal messages on `teams.live.com`, and see consistent parity **Anrufen** actions.

**Blocked by:** 01: Live Teams Sessions, Tokio Runtime Bridge & Persistent Sign-In

**Status:** ready-for-agent

- [ ] Provider (`xbabel-teams`): Org **DirectoryPerson** search uses live `SubstrateSearch` and opening a **DirectoryPerson** resolves or creates the canonical 1:1 **Conversation** via `ThreadMembers::create_one_to_one` (never fabricating an offline identifier when connected).
- [ ] Provider (`xbabel-teams`): Personal live page-fetch executes **DirectoryPerson** search, **Conversation** list, message history, and message send on `teams.live.com`, while unresearched Personal operations (calling, realtime, **Presence**, reactions, edit, delete, typing, read receipts, **ScheduledMessage**s, **Channel**s) return clear provider errors.
- [ ] Hub (`HubController` / Hub UI): Compact **DirectoryPerson** search input in the Call toolbar (and Chats) opens a floating results dropdown filtered by **Context**, keeps matched **Person** emails linked without mutating **AddressBookSource**s, opens the 1:1 **Conversation** on row or **Chat** click, and exposes **Anrufen** (resolving the 1:1 **Conversation** before dialing on Org; surfacing the Wave-2 unavailable message on Personal without crashing).
- [ ] Headless test at the `xbabel-teams` Provider seam and the `HubController` / Hub UI seam.
