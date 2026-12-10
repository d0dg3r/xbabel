# 01: The screenshot profile moves into the repository

**What to build:** The screenshot profile that today lives in the owner's `xbabel-worktrees/screenshot-profile/` moves into the repository under `tools/screenshot-profile/`: the namespace jail, the seeder, the fake DAV server, the avatar maker, the run, reseed and stop scripts and its README. The seeder becomes a workspace member and builds against the crates of this checkout instead of a detached worktree, so the quality gate builds and tests it. `./run.sh de` from the repository starts the **Hub** with the German seed exactly as today. Generated state (`profile/`, `target/`, `screenshots/`, logs) is ignored by git. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `Cargo.toml`, `tools/screenshot-profile/**` (new), `.gitignore`

**Status:** ready-for-agent

- [ ] The seeder is a workspace member; `./scripts/quality-gate.sh` builds and tests it.
- [ ] A seeder test seeds into a temporary profile and reads it back through the real store API: the **Account**s, **Person**s, **CalendarSource**s, **UnifiedEvent**s, **Conversation**s, **Channel**s, **SpeedDial**s and **DraftProposal**s the profile README lists are there.
- [ ] The seeder still refuses to run when the XDG dirs are outside the profile or the session bus is the real one. Tested on the seeder.
- [ ] No moved file carries a real name, e-mail address, phone number, host or account. Only `example.com`, `example.org`, the +41 79 000 00 0x numbers and the documented fake keyring password remain. The check is noted under `## Comments`.
- [ ] `profile/`, `target/`, `screenshots/` and logs under `tools/screenshot-profile/` are ignored by git.
- [ ] **Manual:** `./run.sh de` from the repository starts the **Hub** inside the jail with the German seed, and `./stop.sh` ends the jail. Noted under `## Comments`.
