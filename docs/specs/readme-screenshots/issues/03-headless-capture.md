# 03: Headless capture of the screens a seed reaches

**What to build:** `scripts/dev/readme-screenshots.sh` makes the README pictures without the user's desktop. It reseeds the profile in English, starts a headless wlroots compositor (sway with the headless backend) inside the jail with one output at 1600×1000, scale 1, no window decorations, and starts the **Hub** in English so its window fills the output. For each picture it opens the screen through `XBABEL_SCREEN` or the launch section, captures the output with `grim`, compresses with `oxipng`, and stops the jail. This ticket covers the four screens the seed already reaches: `today`, `calendar-week`, `people` and `drafts`. The jail no longer bind-mounts the host Wayland socket for this run. See [spec](../spec.md).

**Blocked by:** 02, calendar-grid 01–07

**Touches:** `tools/screenshot-profile/lib/jail.sh`, `tools/screenshot-profile/run.sh`, `scripts/dev/readme-screenshots.sh` (new), `docs/screenshots/` (new)

**Status:** ready-for-agent

- [x] The script exits non-zero with one clear line when sway, `grim` or `oxipng` is missing.
- [x] The run uses no host Wayland socket, no `wtype` and no focus change on the user's desktop.
- [x] The script writes `today.png`, `calendar-week.png`, `people.png` and `drafts.png` to `docs/screenshots/`, each 1600×1000 and compressed.
- [x] Two runs in a row on the same commit give pictures that differ only where the clock shows (dates and times).
- [x] The profile README documents the script, its dependencies and that pictures are never edited by hand.
- [ ] **Manual:** the owner looks at the four pictures: English UI, English seed content, no real name, address or account, nothing cut off. Noted under `## Comments` with date.

- **Implementer (2026-12-10).** New `scripts/dev/readme-screenshots.sh` plus `tools/screenshot-profile/lib/headless-capture.sh` (new, runs inside the jail; outside `Touches`). `run.sh` with `XBABEL_CAPTURE=<png>` runs the jail with `JAIL_HEADLESS=1`; `lib/jail.sh` then binds no host Wayland socket, unsets `WAYLAND_DISPLAY`/`SWAYSOCK` and clears stale `wayland-*`/`sway-ipc.*` from `profile/runtime` (mounted over `/run/user/<uid>`, so sway's socket path stays short; libwayland picked `wayland-1`, the helper detects the name). sway: headless backend, `HEADLESS-1` 1600×1000 scale 1, `default_border none`, no Xwayland, no swaybg, no libinput. Settle: two `grim` captures one second apart must be byte-equal (max 40 s), size checked from the PNG header, then `oxipng --opt 4 --strip safe`. Pictures: `today` (launch `today`), `calendar-week` (launch `calendar`, Week is the default view), `people` (launch `personen`), `drafts` (launch `drafts` + `XBABEL_SCREEN=drafts-preview`, so a **DraftProposal** shows in the preview).
- **Tests.** `scripts/dev/test-readme-screenshots.sh` (red first: script missing): each of `SWAY`/`SWAYMSG`/`GRIM`/`OXIPNG` pointed at a missing path gives exit ≠ 0 and exactly one line naming the tool, before build or seed; `JAIL_HEADLESS=1 lib/jail.sh` sees `WAYLAND_DISPLAY` unset and no `wayland-*` in its runtime dir (without the flag the same probe sees `wayland-0`, checked). The capture itself has no automated test (spec).
- **Runs.** Two runs in a row on the same commit (app from `target-shared/ticket-readme-screenshots-03`, no `tools/screenshot-profile/target`): all four PNGs byte-identical, each 1600×1000, 45–89 kB. The jail's private bus logs that xdg-desktop-portal-hyprland cannot reach a compositor; that is the expected result of no host socket. Implementer looked at all four: English UI and English seed (Anna Example, Eva Fiction, Project Northern Lights, Example-domain addresses), nothing cut off except the Today column's Quick Links card, which continues below the 1000 px fold as in any window of that height; on `calendar-week` the short «Dentist» event's title overlaps its time row (app rendering, not capture).

- 2026-12-11 (agent, spec close): Everything an agent can check is done; the **Manual** box above stays open for the owner, so this ticket stays `ready-for-human`.
- 2026-12-31 (owner): the agent takes the pictures again after the Today loop is on `main` and does the **Manual** check itself.
