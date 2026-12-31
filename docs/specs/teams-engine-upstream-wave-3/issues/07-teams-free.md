# 07: Teams Free: calls, status and names

**Status:** done

**Blocked by:** 02

**Touches:** vendor/teams-engine/crates/chatsvc/src/personal*, vendor/teams-engine/crates/session, crates/xbabel-teams/src/personal*

## What to build

A status that can be set, names in place of «Unknown User», mentions and reactions. The personal 1:1 **Call** is ticket 17.

## Commits

- `699e3729` fix(status): your status on a personal account can be set and no longer stays on Away (#984)
- `48963f9d` fix(personal): people in Teams Free chats show their name instead of Unknown User (#1941)
- `a3d12d8c` fix(personal): the status of a Teams Free account can be set in every region (#1940)
- `01ddac1a` fix(personal): Activity shows mentions, replies and reactions of a Teams Free account (#1942)
- `0a33929d` fix(composer): typing @ offers people in chats of a personal account
- `4d3a211c` fix(personal): a reaction set here shows its emoji in Teams (#1778)
- `aec61ba5` fix(personal): download OneDrive personal content files via download.aspx (#1967)
- `c2b2143b` fix(personal): show chat previews for OneDrive image attachments (#2197)
- `71402e2c` fix(personal): persist chat and account settings on Teams Free (#2205)

## Acceptance criteria

- [x] Every commit above is taken, adapted or skipped with a reason in the ledger
- [x] Upstream tests that come with a commit are green in the `calling`, `session` and `chatsvc` crates
- [x] Existing **Hub** and **Provider** tests stay green in the workspace run; where a commit and our own tests disagree, our tests win and the ledger says so
- [x] The **Hub** edits, deletes, brings back and reacts on messages of a personal **Account**, and says so when the page is not connected

## Notes

- The whole `personal/` layer was lifted to upstream `fd078172` in one step. Ours was older than the base of the nine commits, so taking them one by one would have meant writing them again.
- Kept from us: the address list that is exact by path, no query or fragment on a media address, the size limit of the caller, no secret in an answer of the page, and an encoding that also runs outside a browser.
- `UserPresence` has no field for «out of office» here. The activity `OutOfOffice` still arrives.
- The engine can now set the own status, send pictures and voice messages, and read names. The **Hub** uses none of that for a personal **Account** yet.
