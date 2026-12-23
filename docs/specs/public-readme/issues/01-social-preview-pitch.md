# 01: Social preview carries the new pitch

**What to build:** A visitor who shares the GitHub link sees the lockup and the **Today** picture plus the new pitch, not the old «calendars, meetings, and work chat» lines. The existing preview command rebuilds the image. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `scripts/dev/public-release/social-preview.sh`, `assets/social-preview.png`, `scripts/dev/public-release/test-social-preview.sh`

**Status:** done

- [x] The preview script's tagline carries the locked pitch (shortened only to fit the card, meaning unchanged) and no longer draws «One native desktop hub / for calendars, meetings, / and work chat.»
- [x] The rebuilt `assets/social-preview.png` is 1280×640, under 1 MB, and still shows the lockup and the **Today** picture.
- [x] The rebuilt image shows no real name, address, or account.
- [x] Headless check: the script text and the image dimensions/size are asserted; a run of the preview command writes the new card.
- [x] `scripts/check-agent-guardrails.sh` stays green.

## Comments

**2026-12-22:** The preview script now draws the locked pitch, wrapped to fit the card, and «Linux today · macOS next» in place of «Rust · GPUI · Linux». `assets/social-preview.png` was rebuilt with `scripts/dev/public-release/social-preview.sh` (1280×640, about 117 KB). Headless check: `scripts/dev/public-release/test-social-preview.sh`.
