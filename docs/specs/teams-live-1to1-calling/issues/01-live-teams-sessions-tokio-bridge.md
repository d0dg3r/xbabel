# 01: Live Teams Sessions, Tokio Runtime Bridge & Persistent Sign-In

**What to build:** Live Org and Personal **Account** **Session**s attach automatically over Chromium CDP when started, keep sign-in persistent inside the browser profile with zero plaintext tokens or credentials on disk, and pump live async events into the **Hub** through a background Tokio runtime.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Provider (`xbabel-teams`): Org **Session** attaches two `session::Transport` handles (`session` + `poll_session`), Personal attaches one page-fetch `SessionConfig::for_personal()` handle, and post-sign-in invokes `persist_msal_key()` with zero plaintext tokens written to disk.
- [ ] Hub (`HubController`): Attaching live Org and Personal **Session**s brings both **Account**s online concurrently under the **Context** filter (`All`, `Work`, `Personal`) without restarting either **Account**.
- [ ] Hub (`HubController`): Live **Session** or transport failures surface openly in the **Hub** without wiping cached **Conversation** summaries or falling back to a page bridge.
- [ ] Headless test at the `xbabel-teams` Provider seam (fake `session::Transport`) and the `HubController` seam (fake providers and injected runtime events).
