# 07: Teams Free: calls, status and names

**Status:** ready-for-agent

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

- [ ] Every commit above is taken, adapted or skipped with a reason in the ledger
- [ ] Upstream tests that come with a commit are green in the `calling`, `session` and `chatsvc` crates
- [ ] Existing **Hub** and **Provider** tests stay green in the workspace run; where a commit and our own tests disagree, our tests win and the ledger says so
