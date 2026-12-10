# 02: Opening a Personal Conversation marks it read in Teams

**What to build:** `mark_read` on a Personal **Conversation** writes `PUT https://teams.live.com/api/chatsvc/consumer/v1/users/ME/conversations/<id>/properties?name=consumptionhorizon` with `{"consumptionhorizon": "<last arrival ms>;<now ms>;0"}` through the Personal page fetch, like Org's `mark_org_read`. See [spec](../spec.md), «Read».

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Provider: `mark_read` posts the PUT on the consumer path with the newest arrival time of that **Conversation**; the `ReadReceipts` gate is gone for Personal.
- [ ] Provider: a refused PUT returns the **Provider** error.
- [ ] Hub: opening a Personal **Conversation** in `HubController` reaches the Personal `mark_read`, and the row stays read after the next list refresh that carries the new horizon.
- [ ] **Manual:** the phone account sends a message; opening the Personal **Conversation** in xbabel clears the unread dot, it stays cleared after a refresh, and the phone shows the message as seen. Result under `## Comments`; this check is what marks the route researched.

## Comments
