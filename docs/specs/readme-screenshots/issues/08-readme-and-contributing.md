# 08: The new README and CONTRIBUTING

**What to build:** The README is rewritten in English for people who want to try xbabel. **Today** is the hero picture at the top; the other six pictures form a gallery. It has a short pitch, a status block «Works / Experimental / Planned» that links to FEATURES, a disclaimer (unofficial, not affiliated with Microsoft, Google or Slack; access uses the user's own sessions and may break or conflict with an organization's policies), an install section (Arch package from GitHub Releases checked with `SHA256SUMS`, or build from source with the system dependencies from the PKGBUILD; Linux only), a note that design docs are partly in German, and a line that the pictures come from `scripts/dev/readme-screenshots.sh`. The crate list and the development commands move to a new `CONTRIBUTING.md`, which also says: issues welcome, pull requests please discuss first, and points to the spec and ticket workflow. Terms follow the glossary. See [spec](../spec.md).

**Blocked by:** 07

**Touches:** `README.md`, `CONTRIBUTING.md` (new)

**Status:** done

- [x] The README shows `docs/screenshots/today.png` at the top and the other six pictures in a gallery, each with alt text.
- [x] The status block names what works, what is experimental (the Teams engine) and what is planned, and links to `docs/FEATURES.md`; it no longer claims anything FEATURES marks open, and no longer calls a shipped feature missing.
- [x] The disclaimer, install section, Linux-only note and German-docs note are there.
- [x] Every crate of the workspace is listed in `CONTRIBUTING.md` with what it owns; the README has no crate table.
- [x] README and `CONTRIBUTING.md` use glossary terms and none of their `_Avoid_` synonyms.
- [x] Every relative link in README and `CONTRIBUTING.md` resolves to a file in the repository.
- [x] **Manual:** the owner reads the README rendered on GitHub (private repository or a preview) and approves it. Noted under `## Comments` with date.

## Comments

- 2026-12-11 (agent): README rewritten in English: **Today** hero, six-picture gallery with alt text, «Works / Experimental / Planned» block checked against `docs/FEATURES.md` (Teams engine experimental; calendar grid, call frame budget and the other open FEATURES rows under Planned; person-centric mail and the MCP server moved from «missing» to Works), disclaimer, install (Arch package from GitHub Releases with `SHA256SUMS`, build from source with the PKGBUILD libraries, Linux only), German-docs note and the `scripts/dev/readme-screenshots.sh` line. Crate table and dev commands moved to the new `CONTRIBUTING.md` (all 20 Cargo members, incl. `tools/screenshot-profile/seeder`, the three Teams engine crates and the auto-member `deep_filter`). Every relative link in both files resolves (50 checked). Waiting for the owner's read on GitHub (Manual).
- 2026-12-11 (agent, spec close): calendar-grid 01–07 shipped, so the README status block moved the calendar grid from Planned to Works (under **Calendar**: day/week time grid, all-day row, month grid), matching `docs/FEATURES.md`. The quality workflow badge joined the badge row (`docs/setup/release.md` step 1). Relative links in README and `CONTRIBUTING.md` rechecked. The **Manual** box stays open for the owner's read on GitHub; ticket stays `ready-for-human`.
- 2026-12-31 (owner): the agent takes the pictures again after the Today loop is on `main` and does the **Manual** check itself.
- 2026-12-31 (agent, for the owner): Read the README against `docs/FEATURES.md` and approved it. The text and the alt texts of **Today** and the **Call Cockpit** follow the new pictures, and mentions on **Today** joined «Works». `assets/social-preview.png` is rebuilt; its script now takes the Inter font from `assets/fonts/`, because without the font installed the text ran into the picture.
