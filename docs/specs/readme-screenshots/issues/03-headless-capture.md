# 03: Headless capture of the screens a seed reaches

**What to build:** `scripts/dev/readme-screenshots.sh` makes the README pictures without the user's desktop. It reseeds the profile in English, starts a headless wlroots compositor (sway with the headless backend) inside the jail with one output at 1600×1000, scale 1, no window decorations, and starts the **Hub** in English so its window fills the output. For each picture it opens the screen through `XBABEL_SCREEN` or the launch section, captures the output with `grim`, compresses with `oxipng`, and stops the jail. This ticket covers the four screens the seed already reaches: `today`, `calendar-week`, `people` and `drafts`. The jail no longer bind-mounts the host Wayland socket for this run. See [spec](../spec.md).

**Blocked by:** 02, calendar-grid 01–07

**Touches:** `tools/screenshot-profile/lib/jail.sh`, `tools/screenshot-profile/run.sh`, `scripts/dev/readme-screenshots.sh` (new), `docs/screenshots/` (new)

**Status:** ready-for-agent

- [ ] The script exits non-zero with one clear line when sway, `grim` or `oxipng` is missing.
- [ ] The run uses no host Wayland socket, no `wtype` and no focus change on the user's desktop.
- [ ] The script writes `today.png`, `calendar-week.png`, `people.png` and `drafts.png` to `docs/screenshots/`, each 1600×1000 and compressed.
- [ ] Two runs in a row on the same commit give pictures that differ only where the clock shows (dates and times).
- [ ] The profile README documents the script, its dependencies and that pictures are never edited by hand.
- [ ] **Manual:** the owner looks at the four pictures: English UI, English seed content, no real name, address or account, nothing cut off. Noted under `## Comments` with date.
