# 08: The new README and CONTRIBUTING

**What to build:** The README is rewritten in English for people who want to try xbabel. **Today** is the hero picture at the top; the other six pictures form a gallery. It has a short pitch, a status block «Works / Experimental / Planned» that links to FEATURES, a disclaimer (unofficial, not affiliated with Microsoft, Google or Slack; access uses the user's own sessions and may break or conflict with an organization's policies), an install section (Arch package from GitHub Releases checked with `SHA256SUMS`, or build from source with the system dependencies from the PKGBUILD; Linux only), a note that design docs are partly in German, and a line that the pictures come from `scripts/dev/readme-screenshots.sh`. The crate list and the development commands move to a new `CONTRIBUTING.md`, which also says: issues welcome, pull requests please discuss first, and points to the spec and ticket workflow. Terms follow the glossary. See [spec](../spec.md).

**Blocked by:** 07

**Touches:** `README.md`, `CONTRIBUTING.md` (new)

**Status:** ready-for-agent

- [ ] The README shows `docs/screenshots/today.png` at the top and the other six pictures in a gallery, each with alt text.
- [ ] The status block names what works, what is experimental (the Teams engine) and what is planned, and links to `docs/FEATURES.md`; it no longer claims anything FEATURES marks open, and no longer calls a shipped feature missing.
- [ ] The disclaimer, install section, Linux-only note and German-docs note are there.
- [ ] Every crate of the workspace is listed in `CONTRIBUTING.md` with what it owns; the README has no crate table.
- [ ] README and `CONTRIBUTING.md` use glossary terms and none of their `_Avoid_` synonyms.
- [ ] Every relative link in README and `CONTRIBUTING.md` resolves to a file in the repository.
- [ ] **Manual:** the owner reads the README rendered on GitHub (private repository or a preview) and approves it. Noted under `## Comments` with date.
