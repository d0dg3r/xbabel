# 08: Opening a hidden Personal chat in xbabel unhides it in Teams

**What to build:** Follow-up to ticket 07 from the live check on 2026-12-10 (see `teams-personal-1to1-ring` ticket 05). A Personal 1:1 that Teams keeps hidden comes back in the **Hub** list while it has an unread message (ticket 07). Once the user reads it in xbabel, it is still hidden in Teams. The **Hub** list then drops it again, while the user may still be in it. In Teams web the user reads such a message by opening the chat, and the assumption to check is that opening it unhides it in Teams. xbabel should do the same: opening a hidden Personal **Conversation** in the **Hub** unhides it in Teams, so it stays in both lists. The request Teams web sends is not known yet. See [spec](../spec.md) and [ADR-0033](../../../adr/0033-conversation-list-follows-the-teams-web-window.md).

**Blocked by:** None (can start immediately)

**Touches:** to be decided after the capture (`vendor/teams-engine/crates/chatsvc`, `crates/xbabel-teams/src/personal_chat/`)

**Status:** ready-for-agent

- [x] **Capture, first** (2026-12-10, see Comments): in Teams web (teams.live.com, Personal account), a hidden 1:1 receives a message, and the user opens it from the list. Record every request after the click to `*.skype.com`, `teams.live.com` and `msgapi` (method, URL path without ids or tokens, JSON body keys), then check whether the chat stays listed after a reload. Note the result under `## Comments`. If opening does not unhide it, close this ticket as `wontfix` with that note.
- [ ] Provider: opening a hidden Personal **Conversation** sends the show request once: `unpinnedTime` and `historyHiddenTime` set to null on the consumer path (`Conversations::set_hidden_at(id, None)`, the Org «show again» request). Its fixture records it, and it carries no token or cookie.
- [ ] Hub: after a hidden Personal **Conversation** is opened in the **Hub** and its message read, the **Conversation** stays in the list on the next listing.
- [ ] **Manual:** the user reads a returning hidden 1:1 in xbabel. It stays in the xbabel list and in Teams web after a reload. The result is noted under `## Comments`.

## Comments
- 2026-12-10 capture (xbabel's windowless Personal Chromium, DevTools on the page, its service worker and workers; hosts, paths and body keys only): opening that hidden 1:1 on the page sent only `GET`s (the messages and the per-member read-horizon list), no write. Teams web itself does not unhide a hidden chat when it is opened; after it is read, Teams web drops it too (teams-personal-1to1-ring ticket 05 saw the page's list lose it). So parity with Teams web would keep the bug. Decision (the user asked for the chat to stay, 2026-12-10): xbabel unhides it in Teams with the request Org already uses for «show again» (`Conversations::set_hidden_at(id, None)`: PUT `unpinnedTime` null and `historyHiddenTime` null under `…/properties?name=…`), on the consumer chat path that `mark_read` uses since `teams-personal-presence-and-read` ticket 02. Not captured from the consumer page; the manual check proves it by effect, as with that read horizon.
- 2026-12-10 live (`teams-personal-presence-and-read` 02): after opening and reading the hidden 1:1 in xbabel, it left the xbabel list and came back only with the next message from the phone.
