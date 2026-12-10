# 01: Personal Participant Presence from the consumer presence service

**What to build:** The Personal **Provider** answers `presence_for_participant` and `current_presence` from `POST https://teams.live.com/ups/global/v1/presence/getpresence/` through the Personal page fetch, and the **Hub** shows that **Presence** on Personal 1:1 rows and the **Conversation** header, refreshed on the Org presence cadence. See [spec](../spec.md), «Presence read» and «Own Presence».

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Provider: a refresh posts one `getpresence` with the **Participant** MRIs of the visible Personal 1:1 **Conversation**s plus the own MRI; the body carries no token or cookie.
- [ ] Provider: `presence_for_participant` maps `availability` `Available` and `Busy` from a canned answer; an unknown value maps to Offline; a **Participant** missing from the answer stays an error, not Available.
- [ ] Provider: `current_presence` returns the own MRI's mapped **Presence**.
- [ ] Provider: a refused `getpresence` returns the **Provider** error; the cached values stay.
- [ ] Hub: a Personal 1:1 row shows the **Participant** **Presence** after a refresh, and a later refresh with Busy changes it.
- [ ] **Manual:** the phone account sets Busy, then Available; the Personal row in xbabel follows within a refresh.

## Comments
