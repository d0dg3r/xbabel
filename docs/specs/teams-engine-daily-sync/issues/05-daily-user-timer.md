# 05: Daily user timer runs inventory and briefing

**What to build:** A systemd user timer fires once a day in Europe/Zurich and runs inventory plus the deterministic briefing. The unit does not cherry-pick, does not open a pull request, and does not edit the ledger. Install notes live with the other setup docs.

**Blocked by:** 03 Briefing in XDG state, ledger stays put.

**Touches:** `scripts/upstream-daily-sync.sh`, `scripts/systemd/xbabel-upstream-sync.service`, `scripts/systemd/xbabel-upstream-sync.timer`, `docs/setup/upstream-daily-sync.md`

**Status:** done

- [x] Daily wrapper: one invocation runs the inventory command and the briefing command. The test drives the wrapper with fixture paths.
- [x] Daily wrapper: the ledger file's bytes are identical before and after the run.
- [x] Timer unit: `OnCalendar` is daily and the unit comments name Europe/Zurich. The service unit starts the wrapper and names no cherry-pick or pull-request command.
- [x] Setup note: install is `systemctl --user`, and the note says the timer writes a briefing only.
- [x] Headless test at the seam each checkbox names.
