# Feature Spec: Public README

**Status:** ready-for-agent (tickets 01–03 agent; 04 owner read)

Goes with [ADR-0037](../../adr/0037-public-release-with-rewritten-history.md) (the public release), [ADR-0039](../../adr/0039-provider-admission-by-daily-driver-and-feasibility.md) (provider admission), and [ADR-0040](../../adr/0040-rudimentary-mail-client-in-the-hub.md) (rudimentary mail). Builds on the pictures of [readme-screenshots](../readme-screenshots/spec.md). The public cutover in [public-release](../public-release/spec.md) waits for this spec, so the first public page shows the new thesis.

Layout verdict from the prototype: **Story** chapters, with the social-preview image as the hero. The prototype stays a primary source off the public tree; the README itself is rewritten, not copied from the prototype HTML.

## Problem Statement

xbabel is about to go public. The current README is honest and complete, but it reads like a status report. A visitor cannot see the product goal in one glance: one screen for the day, only the useful slice of each original client, the rest stays in that client or becomes a feature request. The README still says xbabel is not a mail client and lists Discord and other messengers as banned by brand. Both of those statements are now wrong. Contributing currently asks every pull request to discuss first, which fights the wish that anyone may join. There is no code of conduct. The social preview still says «calendars, meetings, and work chat» and does not carry the new pitch. The public cutover would freeze that old face.

## Solution

Rewrite the public face in English for a person who wants to try the **Hub**. The social-preview image is the hero. Under it: badges, the agreed pitch, a one-line Teams warning, then three story chapters (see the day; only what you need; meet, call, contribute), each with its pictures. People follows the chapters so the seven existing screenshots remain. Status, install, and a contribute block follow. Glossary bold stays in CONTRIBUTING and the design docs, not on the first screen.

The pitch, locked in the grill:

> xbabel is a native Linux desktop hub. Calendars, meetings, calls, chat, and mail sit on one screen, so you can see your day at a glance. It takes the useful slice of each original client. Everything else stays in that client, or becomes a feature request.

Linux today, macOS follows. Windows is not promised on the README. Further chat **Provider**s are not banned by brand; they land only when they pass daily-driver use and feasibility, and the owner decides. The rudimentary mail client is Planned; Works stays the person-centric mail history that ships today. Arch package and build from source stay the supported installs; other distributions build from source. Issues and feature requests are welcome; small pull requests may land directly; larger features start as an issue. A short code of conduct lands before the public switch. The social preview is rebuilt so it carries the same pitch.

## User Stories

1. As a visitor, I want the social-preview image at the top of the README, so that I see the product before I read.
2. As a visitor, I want the locked pitch under that image, so that I know xbabel is a **Hub** for the day at a glance, not a clone of every client.
3. As a visitor, I want the first screen in plain English, so that I understand the product before I learn glossary words.
4. As a visitor, I want a one-line warning that Teams uses my own session and can break, so that the hero does not look like a finished Teams replacement.
5. As a visitor, I want a chapter that shows **Today** and the week calendar, so that I see the day at a glance.
6. As a visitor, I want a chapter that shows chat and drafts, so that I see the useful slice and that **Babelfish** only proposes.
7. As a visitor, I want a chapter that shows the **Call** cockpit and the command palette, so that I see meetings, calls, and keyboard search.
8. As a visitor, I want the People picture as well, so that the seven existing screenshots still appear.
9. As a visitor, I want each picture to keep its existing alt text or an equivalent plain-English caption, so that the page still works without images.
10. As a visitor, I want Works / Experimental / Preview / Planned to stay honest against FEATURES, so that the README does not claim unshipped work.
11. As a visitor, I want the rudimentary mail client under Planned, and person-centric mail history under Works, so that the README matches the built **Hub**.
12. As a visitor, I want no brand ban on Discord, WhatsApp, Telegram, Signal, or iMessage, so that the README matches ADR-0039.
13. As a visitor, I want one sentence that further chat **Provider**s can land after the daily-driver and feasibility tests, so that a feature request has a rule.
14. As a visitor, I want folders, labels, mail rules, and signatures named as staying in the original mail client, so that the mail slice is clear.
15. As a visitor, I want Linux today and macOS next, so that I know whether I can run it.
16. As a visitor, I do not want Windows promised on the README, so that an internal platform plan is not a public pledge.
17. As a visitor on Arch Linux, I want the existing package install with checksums, so that I can install a release.
18. As a visitor on another Linux distribution, I want to be told to build from source, so that I am not sent to a missing package.
19. As a visitor, I want the unofficial-project disclaimer to stay, so that I know xbabel is not Microsoft, Google, or Slack.
20. As a visitor, I want the secrets sentence to stay: keyring, no Teams **Session** data in plain files.
21. As a would-be contributor, I want a contribute block on the README, so that I see I may join without opening CONTRIBUTING first.
22. As a would-be contributor, I want issues and feature requests welcome without a precondition, so that a missing daily action has a door.
23. As a would-be contributor, I want small pull requests (docs, copy, obvious fixes) allowed without a prior spec, so that tiny help is not blocked.
24. As a would-be contributor, I want larger features to start as an issue, so that the **Hub** tests still apply.
25. As a would-be contributor, I want CONTRIBUTING to match that contribute block, so that the two files do not contradict.
26. As a would-be contributor, I want a code of conduct before the repository is public, so that «anyone may join» has house rules.
27. As a would-be contributor, I want CONTRIBUTING to keep the glossary rule for code, tests, and docs, so that domain language stays sharp off the landing page.
28. As a visitor who shares the GitHub link, I want the social preview to carry the same pitch as the README, so that the card and the page agree.
29. As a visitor who shares the link, I want the social preview to keep the lockup and the **Today** picture, so that the card still shows the product.
30. As the owner, I want the social preview rebuilt by the existing preview script, so that nobody paints the card by hand.
31. As the owner, I want the public cutover to wait until this README is on `main`, so that the first public visit is the new face.
32. As the owner, I want a guardrail that fails when the README loses the pitch, restores a brand ban, or drops the contribute block, so that the thesis cannot rot.
33. As the owner, I want every relative link in README, CONTRIBUTING, and the code of conduct to resolve, so that a visitor does not hit a dead file.
34. As the owner, I want to read the README rendered on GitHub and approve it, so that the public page is a human check, not only a script.
35. As a security researcher, I want SECURITY reporting to stay as it is, so that this spec does not reopen vulnerability intake.
36. As a visitor, I want the note that design docs are partly German to stay, so that I am not surprised by FEATURES and the ADRs.
37. As a visitor, I want the screenshot provenance line to stay, so that nobody edits the pictures by hand.
38. As the owner, I want FEATURES and the specs index to list this spec, so that the guardrail that every spec is inventoried stays green.

## Implementation Decisions

- **Seam.** The public face is the seam: the README, CONTRIBUTING, the code of conduct, and the social-preview image, as a visitor reads them. No **Hub** controller or **Provider** seam. Tests read those artifacts.
- **Hero.** The social-preview image, not the lockup. The prototype mixed Story chapters with that hero.
- **Pitch.** The locked paragraph above, verbatim, under the hero. Badges may stay. The first screen uses plain English. **Hub** may appear as the product name.
- **Teams line.** Directly under the pitch: Teams runs through the visitor's own signed-in session and can break when Microsoft changes that app.
- **Chapters.** Three: see the day (**Today**, week calendar); only what you need (open chat, drafts); meet, call, contribute (**Call** cockpit, command palette). People follows. Pictures stay the existing headless screenshots.
- **Status.** Keep Works / Experimental / Preview / Planned, checked against FEATURES. Mail client is Planned. Person-centric mail stays Works. macOS is Planned. Windows is omitted from the README. Discord is not listed as out of scope.
- **Admission.** One sentence: further chat **Provider**s can land when they pass daily-driver use and feasibility; the rest stays in the original client or becomes a feature request. ADR-0039 is the rule; the README does not need to cite the ADR number.
- **Install.** Linux only for now. Arch package from GitHub Releases with checksums, or build from source. Other distributions build from source. No AUR promise.
- **Contribute.** README block plus matching CONTRIBUTING: issues welcome; small PRs direct; larger features start as an issue. Code of conduct: a short Contributor Covenant (or equally short equivalent) at the repository root, linked from README and CONTRIBUTING.
- **Social preview.** Rebuild with the existing preview script. Same size and composition (lockup + **Today**). Replace the old three-line tagline with the new pitch, shortened to fit the card if needed, without changing the meaning. «Linux today · macOS next» may replace «Rust · GPUI · Linux» if the pitch needs the room.
- **Cutover.** Public-release cutover stays owner-gated and additionally waits for this spec to land on `main`.
- **Prototype.** Do not ship the prototype HTML as the README. Fold only the winning structure.
- **No Hub code.** This spec does not build the mail client, a Discord **Provider**, or macOS.

## Testing Decisions

- Tests check what a visitor can read or what a script writes, not how the Markdown is authored.
- **README guardrail:** a guardrail in the style of the existing guardrail tests fails when the README lacks the locked pitch, still lists Discord (or the other former brand bans) as out of scope, lacks the contribute invitation, or promises Windows. It passes on the rewritten README.
- **Links:** every relative link in README, CONTRIBUTING, and the code of conduct resolves to a file in the repository.
- **Social preview:** the rebuilt image stays 1280×640 and under 1 MB; the preview script's tagline text matches the new pitch, not the old «work chat» lines.
- **FEATURES / specs index:** this spec's slug appears in both, as the existing FEATURES guardrail already requires.
- **Manual:** the owner reads the README rendered on GitHub (private repository or a preview) and the rebuilt social preview, and notes approval with date.
- **Prior art:** readme-screenshots ticket 08 (relative links, owner read on GitHub); public-release ticket 05 (social preview size); `scripts/test-guardrail-*.sh`.

## Out of Scope

- Building the rudimentary mail client (ADR-0040). That needs its own spec.
- Building a Discord or other new chat **Provider**.
- macOS or Windows ports.
- The public cutover itself (history rewrite, new repository, `v0.1.0`, public switch).
- Translating German specs, ADRs, and FEATURES.
- An animated demo, AUR package, or extra screenshot runs.
- Changing SECURITY reporting, LICENSE, or the screenshot pipeline.
- Contributor licence agreements.

## Further Notes

- The grill locked the pitch, the contribute rules, the platform line, and the mail honesty. The prototype locked the layout: Story plus social-preview hero.
- Until this spec is done, the current README remains the public text in the tree, including the old mail and Discord sentences. Do not flip the repository to public on that text.
- The social preview currently in the tree still shows the old tagline; rebuilding it is part of this spec.
