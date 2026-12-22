# 01: Social preview carries the new pitch

**What to build:** A visitor who shares the GitHub link sees the lockup and the **Today** picture plus the new pitch, not the old «calendars, meetings, and work chat» lines. The existing preview command rebuilds the image. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `scripts/dev/public-release/social-preview.sh`, `assets/social-preview.png`

**Status:** ready-for-agent

- [ ] The preview script's tagline carries the locked pitch (shortened only to fit the card, meaning unchanged) and no longer draws «One native desktop hub / for calendars, meetings, / and work chat.»
- [ ] The rebuilt `assets/social-preview.png` is 1280×640, under 1 MB, and still shows the lockup and the **Today** picture.
- [ ] The rebuilt image shows no real name, address, or account.
- [ ] Headless check: the script text and the image dimensions/size are asserted; a run of the preview command writes the new card.
- [ ] `scripts/check-agent-guardrails.sh` stays green.

## Comments
