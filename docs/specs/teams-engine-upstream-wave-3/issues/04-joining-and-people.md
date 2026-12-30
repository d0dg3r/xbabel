# 04: Joining meetings and the people in them

**Status:** done

**Blocked by:** 02

**Touches:** vendor/teams-engine/crates/calling/src/engine.rs, vendor/teams-engine/crates/calling/src/roster.rs, vendor/teams-engine/crates/calling/src/call/setup.rs

## What to build

Faster joining, the right room for «Meet now», the right people.

## Commits

- `34230987` perf(calls): you are in the meeting right after you click Join (#1520)
- `9d50b53f` fix(calls): the People panel shows one list unless the meeting has roles set up (#1417)
- `53d28e72` fix(calls): Meet now in a group chat joins the chat's room instead of ringing everyone (#1441)
- `fa9e912e` fix(calls): people already in a channel meeting show in People (#920)
- `a25c7190` fix(calls): identify the channel meeting post when answering an incoming ring (#1699)
- `17ff8433` fix(calls): keep the lower meeting preview count through name edits (#1750)
- `c69eb2ce` feat(calls): see who has joined and start muted when three others are present (#645)
- `91711853` fix(calls): forwarded, delegated and call queue calls ring with their own ringtone (#1702)
- `673d2527` feat(calls): see attendees and waiting guests on the live meeting banner (#1755)
- `26c62ec7` fix: main builds again after the banner of channel meetings
- `542bce5c` feat(calls): see who is in a group call before you join (#1982)
- `b6a97dad` fix(calls): say why you were not let into a meeting, show the only other picture whole, readable hand and initials

## Acceptance criteria

- [x] Every commit above is taken, adapted or skipped with a reason in the ledger
- [x] Upstream tests that come with a commit are green in the `calling`, `session` and `chatsvc` crates
- [x] Existing **Hub** and **Provider** tests stay green in the workspace run; where a commit and our own tests disagree, our tests win and the ledger says so

## Notes

- `c360d20b` moved to ticket 05: it builds on `0810a07a`.
- The **Hub** now says why a join ended at the door: turned away, nobody let you in from the **Lobby** in time, meeting full, **Lobby** full.
- The engine can prepare a join, follow who is already in a meeting and give a banner its people. The **Hub** has no join preview yet and uses none of it.
- Not checked: a live **Call**.
