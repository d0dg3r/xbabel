# Feature Spec: README Screenshots

**Status:** ready-for-agent (tickets 01–08 built; the agent takes the pictures again after the Today loop and does the Manual checks in 03, 07 and 08)

Goes with [ADR-0037](../../adr/0037-public-release-with-rewritten-history.md) (the public release). Builds on the screen states of [obsidian-craft-pass-2](../obsidian-craft-pass-2/spec.md) (ticket 24).

## Problem Statement

xbabel is about to go public. Its README has no picture of the **Hub**, so a visitor cannot see what it is before they build it. The screenshots that exist were taken by hand on the owner's desktop from a seeded profile that lives outside the repository. That profile cannot show the two things that sell xbabel most: an open **Conversation** with its messages and a running **Call** in the **Call** Cockpit. Both need a live **Provider**. The seed is German even when the **Hub** runs in English, the command palette needs keystrokes typed into whatever window has focus, and nobody but the owner can make the pictures again, so they would go stale without anyone noticing.

## Solution

One command, `scripts/dev/readme-screenshots.sh`, makes all README pictures again, the same every time, on any Linux machine with the build dependencies. It seeds an English profile with made-up data, starts the **Hub** inside the existing namespace jail under a headless Wayland compositor, opens each picture's screen through `XBABEL_SCREEN`, captures the window at 1600×1000, and writes compressed PNGs to `docs/screenshots/`. It never touches the user's desktop, real accounts, the real keyring or the network.

For the screens a seed cannot reach, a build with the `screenshot-fixtures` cargo feature attaches a fixture chat **Provider** and a fixture **Call** **Provider** to a Teams Org **Account**, so `chat-open` and `call-cockpit` show a real-looking **Conversation** and **Call**. A third new state, `palette`, opens the command palette with a query already typed. Release builds never contain the feature.

The README is then rewritten in English for people who want to try xbabel, with **Today** as the hero picture and a gallery of six more.

## User Stories

1. As a visitor of the GitHub page, I want a picture of the **Hub** at the top of the README, so that I see what xbabel is before I read anything.
2. As a visitor, I want a gallery of the main screens, so that I can judge whether xbabel covers what I need.
3. As a visitor, I want the pictures to show plausible English content, so that the **Hub** looks like something I would use, not a German test fixture.
4. As a visitor, I want to see an open **Conversation** with reactions, a quoted reply, a **CodeBlock** and a link, so that I know the chat is more than a list.
5. As a visitor, I want to see the **Call** Cockpit during a **Call**, so that I know xbabel places calls itself.
6. As a visitor, I want to see the command palette finding a **Person**, a **Conversation** and an event for one query, so that I understand `Ctrl+K`.
7. As a visitor, I want to see a **DraftProposal** in Drafts, so that I understand that **Babelfish** only drafts.
8. As the owner, I want one command that makes every README picture again, so that the pictures follow the UI.
9. As the owner, I want that command to run without my desktop, so that it never types into my editor or steals focus.
10. As the owner, I want the pictures always at the same size and scale, so that a diff of two runs shows only real changes.
11. As the owner, I want the screenshot profile in the repository, so that a contributor can make the pictures too.
12. As the owner, I want the seed in English or German by argument, so that German pictures stay possible.
13. As the owner, I want the run to use no real account, secret, keyring or network, so that nothing private can end up in a picture.
14. As the owner, I want the fixture **Provider**s only in a build that asks for them, so that a released **Hub** cannot show made-up messages.
15. As the owner, I want a check that fails when the release build or the plain build turns the fixtures on, so that this cannot change by accident.
16. As the owner, I want an unknown or fixture-only screen state in a build without fixtures to be ignored and logged once, as today, so that a release build never breaks on a stray variable.
17. As the owner, I want the fixture texts in English and German following the **InterfaceLanguage**, so that both languages show matching content.
18. As the owner, I want opening a screen state to save nothing, including the docking of a companion widget, so that the profile stays as seeded.
19. As the owner, I want the PNGs compressed, so that the repository does not grow by megabytes per run.
20. As a contributor, I want the README to say how the pictures are made, so that I do not edit them by hand.

## Implementation Decisions

- **Seams.** The `HubController` is the one seam for the three new screen states, through `apply_named_screen_state` as the existing states do. The fixture **Provider**s attach through `attach_chat_provider` and `attach_call_provider`, the same methods a live session uses. The shell start attaches them before it applies the screen state. The seeder is tested through the real store API it writes with. The release-build rule is a guardrail script check. The capture script has no automated test.
- **New screen states.**
  - `chat-open`: Chats section, the Teams Org Direct **Conversation** with Anna open, its messages loaded from the fixture chat **Provider**, the **Context** Inspector open.
  - `call-cockpit`: a running 1:1 **Call** with Anna on the Teams Org **Account**, placed through the **Hub**'s own place-call path against the fixture **Call** **Provider**, which answers at once; camera off, so the monogram **Avatar** shows; the «Calendar» companion widget docked.
  - `palette`: the command palette open with the query «Anna» and its hits. The palette's open state belongs to the shell, so the controller holds a pending palette query that the shell reads once at start and then clears.
- **Screen states save nothing.** Docking a companion widget for `call-cockpit` changes only the shown layout, not the stored widget layout. The existing test that a screen state leaves the configuration untouched extends to the store.
- **The `screenshot-fixtures` feature** lives in the app crate. It adds a fixture module with a chat **Provider** and a **Call** **Provider** for one Teams Org **Account** of the seed. They reuse the patterns of the existing fake **Provider**s and keep all content in memory. `chat-open` and `call-cockpit` are known names only in a build with the feature. Without it they are unknown names: logged once and ignored.
- **Fixture content.** About eight messages between the user and Anna Example in the Direct **Conversation**, with one reaction, one quoted reply, one **CodeBlock** and one link with a preview title, timestamps from this morning. English and German text chosen by the **InterfaceLanguage**. **Participant** e-mails use `example.com`.
- **Seed language.** The seeder takes the language as an argument (`en` or `de`, default `de`, so existing use stays as it is). English names: Example Corp, Project Northern Lights, Waste collection, Anna Example, Ben Sample and so on. Phone numbers keep the +41 79 000 00 0x pattern. The **Hub**'s time zone stays `Europe/Zurich`.
- **The screenshot profile moves into the repository** under `tools/screenshot-profile/`: jail, seeder, fake DAV server, run, reseed and stop scripts and its README. The seeder becomes a workspace member, so the quality gate builds and tests it. The private keyring's unlock password stays the documented fake.
- **Headless capture.** The jail starts a headless wlroots compositor (sway with the headless backend) with one output at 1600×1000, scale 1, no window decorations. The **Hub** window fills the output. `grim` captures the output. No `wtype`, no focus changes, no host Wayland socket.
- **The picture set**, written to `docs/screenshots/` with stable names: `today`, `calendar-week`, `chat-open`, `call-cockpit`, `palette`, `people`, `drafts`. English UI. PNGs go through `oxipng` before they are written.
- **README.** English. Hero: **Today**. Gallery: the other six. It also has a status block «Works / Experimental / Planned» linking to FEATURES, a disclaimer that xbabel is unofficial and that Teams, Google and Slack access uses the user's own sessions, an install section (Arch package from GitHub Releases with `SHA256SUMS`, or build from source with the system dependencies from the PKGBUILD; Linux only), and a line that the pictures come from `scripts/dev/readme-screenshots.sh`. Crate list and development commands move to `CONTRIBUTING.md`. Terms follow the glossary.

## Testing Decisions

- Tests drive external behaviour only: what the **Hub** shows after a screen state, what the store holds after a seed. They do not check how the fixture **Provider**s are built.
- **`HubController`, with the feature on:**
  - `chat-open` puts the **Hub** in Chats with Anna's **Conversation** open, the fixture messages in its stream, and the Inspector open.
  - `call-cockpit` leaves the **Hub** with a running **Call** with Anna on the Teams Org **Account** and the Calendar widget docked.
  - `palette` leaves a pending palette query «Anna», and the palette search for it returns Anna as a **Person**.
  - The fixture texts follow the **InterfaceLanguage**.
  - No screen state writes to the configuration or the store.
- **`HubController`, with the feature off:** `chat-open` and `call-cockpit` are unknown names and leave the **Hub** at its launch section.
- **Seeder:** an English seed read back through the store has English **Account** names, **Person**s, **UnifiedEvent**s and **Conversation**s and no German fixture name. A German seed stays as it is today.
- **Guardrail:** `scripts/check-agent-guardrails.sh` fails when the PKGBUILD, the release workflow or a default feature set turns on `screenshot-fixtures`.
- **Prior art:** the existing screen-state tests next to the screen-state module (the round trip of names, the «writes nothing to the config» test), the controller tests that attach fake chat and **Call** **Provider**s, and the fake **Provider**s of the Matrix, Slack, Talk and SIP crates.
- **Manual acceptance:** one run of the script on a clean checkout writes all seven PNGs at 1600×1000, no picture shows a real name, address or account, and the owner has looked at them in the README on GitHub.

## Out of Scope

- A **MeetingStage** picture: its Chromium window cannot be faked without the network.
- An animated demo (WebM or GIF). It may come later on the same headless capture.
- German pictures in the README. The seed can do German; the README shows English.
- Cleaning personal data from fixtures and history, the new repository, LICENSE, `SECURITY.md` and the `v0.1.0` release. They belong to the public release under ADR-0037, not to this spec.
- Windows and macOS capture.

## Further Notes

- Until this spec is done, the existing profile in the owner's `xbabel-worktrees/screenshot-profile` stays the reference for the jail. Moving it into the repository includes a check that it carries no real data.
- The public release waits for this spec, so that the first public README already has the full gallery.
