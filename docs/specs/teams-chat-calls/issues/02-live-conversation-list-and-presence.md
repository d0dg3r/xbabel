# 02: Live Conversation List, Presence, and Session Start

**What to build:** From Chats or Calls the user starts a missing Teams **Session** the same way as the existing Teams sign-in. Once a **Session** is up, the inbox refreshes from both **Account**s. **PresenceStatus** is live while that **Session** is up and stays on the last cached value when it is down.

**Blocked by:** 01: Cached Conversation List

**Status:** ready-for-agent

- [ ] Chats and Calls can start the Org **Session** and the Personal **Session**.
- [ ] A live refresh replaces the cached list with the Teams chat list: 1:1, groups, and bots, without channels or meeting chats.
- [ ] A failed refresh leaves the cached list in place and shows the error.
- [ ] **PresenceStatus** updates for the **Account** and its **Conversation**s while its **Session** is up, and remains the last value when the **Session** is down.
- [ ] The Teams adapter proves list and presence against a loopback CDP server. Tests use a recording process spawner and write no tokens to disk.
