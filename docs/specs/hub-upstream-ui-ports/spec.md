# Feature Spec: Hub Ports from the Daily Upstream Wave

**Status:** ready-for-agent

The engine part of the wave is merged (PR #94, [ledger](../../../vendor/teams-engine/UPSTREAM_LEDGER.md)). This spec covers the commits the briefing marked «port» for the **Hub**. Upstream's application shell stays out of tree ([ADR-0021](../../adr/0021-in-tree-teams-engine.md)): each port is written new against our own code.

## Tickets

- [01: A second sign-in click keeps the sign-in window](issues/01-sign-in-click-keeps-the-window.md) (`done`)
- [02: Call menus stay inside the window](issues/02-call-menus-stay-inside-the-window.md) (`done`)
- [03: Babelfish works without freezing the Hub](issues/03-babelfish-off-the-ui.md) (`done`)
- [04: Crafted code marks cannot stall the Hub](issues/04-crafted-code-marks.md) (`done`)
- [05: Stream pictures use bounded memory](issues/05-bounded-stream-pictures.md) (`done`)
- [06: Cards and code are prepared once per message](issues/06-cards-read-once.md) (`done`)
- [07: Attachment marks and empty previews](issues/07-attachment-marks-and-empty-previews.md) (`done`)
- [08: Personal image attachments show inline](issues/08-personal-image-attachments.md) (`done`)
- [09: No Offline mark for a person without a device](issues/09-no-offline-without-a-device.md) (`done`)
- [10: One character for Chinese and Japanese names](issues/10-one-character-for-cjk-names.md) (`done`)
- [11: The Conversation title keeps its space](issues/11-title-keeps-its-space.md) (`done`)
- [12: Select to copy and middle-click paste in the composer](issues/12-primary-selection-in-the-composer.md) (`done`)
- [13: A Teams message link opens in the Hub](issues/13-teams-message-link-opens-in-the-hub.md) (`done`)
- [14: Dependency updates from upstream](issues/14-dependency-updates.md) (`done`)
- [15: Owner live check](issues/15-owner-live-check.md) (`ready-for-human`)
- [16: Owner decisions on new surfaces](issues/16-owner-decisions.md) (`done`)
- [17: Line breaks survive sending to Teams](issues/17-line-breaks-in-sent-teams-messages.md) (`done`)
- [18: A Conversation opens at the newest message](issues/18-conversation-opens-at-the-newest-message.md) (`done`)
- [19: Loaded older messages survive a reload](issues/19-loaded-older-messages-survive-a-reload.md) (`done`)
- [20: The open row carries its Account](issues/20-the-open-row-carries-its-account.md) (`done`)
- [21: Row state is kept by Account](issues/21-row-state-is-kept-by-account.md) (`done`)
- [22: The newest-message test holds under load](issues/22-scroll-test-under-load.md) (`done`)
- [23: A calendar series shows every date](issues/23-calendar-series-show-every-date.md) (`done`)
- [24: Libraries without known advisories](issues/24-libraries-without-known-advisories.md) (`done`)
- [25: Brave keeps the Teams Session](issues/25-brave-keeps-the-teams-session.md) (`done`)
- [26: Retry never sends a message twice](issues/26-retry-never-sends-twice.md) (`done`)
- [27: Mic and camera the organizer turned off](issues/27-mic-and-camera-the-organizer-turned-off.md) (`done`)
- [28: Who is external, a guest, or not verified](issues/28-who-is-external-or-a-guest.md) (`done`)
- [29: Alone in a meeting](issues/29-alone-in-a-meeting.md) (`done`)
- [30: No reminder for a deleted event](issues/30-no-reminder-for-a-deleted-event.md) (`done`)
- [31: Owner decisions from wave 3](issues/31-owner-decisions-from-wave-3.md) (`done`)
- [32: Remind me about a message](issues/32-remind-me-about-a-message.md) (`ready-for-agent`)
- [33: Accept or block a chat from somebody new](issues/33-accept-or-block-a-new-chat.md) (`done`)
- [34: Blocked and possibly harmful messages are marked](issues/34-blocked-and-harmful-messages-are-marked.md) (`done`)
- [35: Join with the sound of the room](issues/35-join-with-the-sound-of-the-room.md) (`done`)
- [36: A spec for screen readers](issues/36-spec-for-screen-readers.md) (`done`)
- [37: Cancelled and moved dates of a series](issues/37-cancelled-and-moved-dates-of-a-series.md) (`done`)
- [38: Copy the text of a message](issues/38-copy-message-text.md) (`ready-for-agent`)
- [39: The avatar in the stream opens the person card](issues/39-person-card-from-the-stream-avatar.md) (`ready-for-agent`)
- [40: `msteams:` links from other applications](issues/40-msteams-links-from-other-applications.md) (`ready-for-agent`)

## Problem Statement

The briefing listed 68 upstream user-interface commits as ports for the **Hub**. It judged them by title. Read against our code, most repair surfaces we do not have, such as a rich text composer, attachments, or text selection. The rest are real for our users:

- A click on «sign in» while the Microsoft sign-in is open kills that window and starts it again. A half-finished sign-in is lost.
- With many devices or windows, the camera, audio, and share menus of a **Call** grow past the window edge.
- Summarise and Translate freeze the whole **Hub** until the local model answers, up to 60 seconds.
- A small crafted picture can fill the memory, pictures are never released, and a crafted message can stall the **Hub**.
- Several rows and marks mislead: empty previews, raw attachment marks, «Offline» for a person Teams knows no device for.

Reading our code also showed two defects of our own that weigh as much: a Teams message typed on several lines likely arrives on one, and nothing brings an opened **Conversation** to its newest message.

## Solution

Port what applies, as thirteen small slices of our own code plus one dependency update. Repair the defects of our own found on the way in the same cut (17, 18, 19, 20). Record a verdict with a reason for every commit, so that the next wave does not judge them again. Put the questions that need a new surface to the owner instead of building them on the side.

## User Stories

1. As a Teams user, I want a second click on the start control to keep my open sign-in, so that I do not type my password and code again.
2. As a Teams user, I want that click to bring the sign-in window to the front, so that I find it behind other windows.
3. As a Teams user, I want the start control to still start a **Session** that is down, so that I can recover from a crash.
4. As a **Call** participant, I want to reach every camera, microphone, and speaker in the menus, so that I can use any device I plugged in.
5. As a **Call** participant on X11, I want to reach every open window in the share menu, so that I can share the right one.
6. As a **Babelfish** user, I want to keep reading and writing while a summary or translation runs, so that a slow model does not stop my work.
7. As a **Babelfish** user, I want to see that it is working and why it failed, so that I do not click again.
8. As a user, I want a crafted message not to stall the **Hub**, so that nobody can lock me out of my chats.
9. As a user, I want a crafted picture not to fill the memory, so that nobody can crash the **Hub**.
10. As a user, I want pictures of closed **Conversation**s released, so that the **Hub** stays light over a working day.
11. As a user, I want the stream to stay smooth in a **Conversation** with many cards and pictures, so that scrolling does not stutter.
12. As a user, I want no raw attachment marks in a message, so that I read only words.
13. As a user, I want the list to say «Bild» or «Datei» when the last message has no words, so that the row is not empty.
14. As a Teams Personal user, I want an attached picture shown in the stream, so that I need not open Teams for it.
15. As a user, I want no «Offline» for a person Teams knows no device for, so that I do not read an absence that nobody reported.
16. As a user, I want one character on the avatar of a Chinese or Japanese name, so that the initials look right.
17. As a user with a small window, I want to read the title of the open **Conversation**, so that I know whom I write to.
18. As a Linux user, I want selected composer text on the primary selection and middle-click to paste it, so that the composer works like my other applications.
19. As a Teams user, I want a link to a Teams message to open that message in the **Hub**, so that I stay out of the browser.
20. As a Teams user, I want a link the **Hub** cannot resolve to open in the browser as today, so that no link is dead.
21. As a maintainer, I want the dependency updates upstream took, so that known problems do not stay in our lockfile.
22. As a maintainer, I want one verdict per upstream commit, so that the next briefing starts from there.
23. As a Teams user, I want my line breaks to arrive, so that a list or a greeting reads as I typed it.
24. As a user, I want a **Conversation** to open at its newest message, so that I do not scroll first.
25. As a user reading older messages, I want new ones not to move the stream, so that I keep my place.

## Implementation Decisions

- **No cherry-pick.** The commits change upstream's shell. A port takes the behaviour, not the code, and gets its own failing test first.
- **Sign-in.** An **Account** whose visible sign-in is running or starting is not started again by the Chats, Calls, or Settings controls. The **Session** brings its page forward instead. A **Session** that is down, or runs without a window, starts as today.
- **Call menus.** The three menus of the control dock share one rule: at most the height the stage offers, then scroll. They move out of the media file, which is near the ceiling.
- **Babelfish.** Summarise and Translate become a begin and a poll, like the other background pairs of the **Hub**. This covers the open **Conversation** and the selected **UnifiedEvent**. One request runs at a time. The result stays a **DraftProposal** ([ADR-0013](../../adr/0013-babelfish-draft-only-mcp.md)).
- **Pictures.** The **Hub** checks the decoded size, width × height × frames, from the file before it hands bytes to the renderer. A refused picture shows the failed mark that exists today. An accepted one is scaled off the UI side to what the stream shows. The cache has a byte limit and releases the oldest pictures; one that is needed again is fetched again.
- **Previews.** The **Provider** says what kind the last message is, the **Hub** words it in the active **InterfaceLanguage**. Slack's file label moves to the same path.
- **Personal pictures.** The engine already has the authenticated download for Teams media objects inside the page. The Personal **Provider** uses it for those addresses only. The token stays in the page ([ADR-0004](../../adr/0004-multi-account-contexts-and-auth.md)).
- **Presence.** «Offline» without a device type means «unknown» and shows no mark. An unknown reading also clears a mark shown before. This changes one sentence of [teams-personal-presence-and-read](../teams-personal-presence-and-read/spec.md) («unknown values to Offline»); ticket 09 amends it.
- **Message links.** Only a click inside the stream. The **Hub** opens the **Conversation** or **Channel** it already lists and scrolls to the message when it is loaded. It does not fetch older history for a link.
- **Line breaks.** Every Teams send path uses one function that escapes the text and writes `<br>`, as the edit does.
- **Stream position.** The stream gets its own scroll state with the rule of the **In-Call-Chat**: follow the newest message only when the reader stands there. Ticket 13 uses the same state.
- **No fork of the UI toolkit.** Nothing here needs a patched toolkit. The two commits that do are questions in ticket 16.
- No glossary change. No new ADR.

## Testing Decisions

A good test checks what the user sees or what a **Provider** returns.

1. **Hub seam:** `HubController` with test **Provider**s. A visible control also needs a test of the shell source or a view test.
2. **Provider seam:** recorded answers in `xbabel-teams`.
3. **Surface seam:** pure geometry and naming rules (menu height, title width, monogram, picture size).

Prior art: the stream link and stream time tests, the Teams **Session** start tests with the recording spawner, the chat column view test of the **Call**, and the avatar surface tests.

Limits on time are tested by counting work or by comparing two input sizes, never by a fixed number of milliseconds.

## Out of Scope

- Everything marked «n/a» below: rich text composer, tables, lists, mention picker, attachments, scheduled send from the **Hub**, downloads, message search, link previews, custom emoji pictures, text selection.
- Editing a Teams message without losing its mentions: [teams-edit-keeps-content](https://github.com/d0dg3r/xbabel/tree/feat/teams-edit-keeps-content/docs/specs/teams-edit-keeps-content) owns it.
- Virtualising the message stream.
- `msteams:` links from other applications.
- Fetching older history for a message link.

## Verdict per upstream commit

HANDOFF counts 69 ports. It lists 68 commits; with the lockfile commit `72974cdc` the count fits.

| Verdict | Count |
| --- | --- |
| Port, ticket here | 13 |
| Port, another spec | 1 |
| Owner decision (ticket 16) | 4 |
| Live check first (ticket 15) | 2 |
| Already so in the **Hub** | 10 |
| n/a, we have no such surface | 38 |
| **Sum** | **68** |

**Port.** `a0f8ffd5` → 01. `508def5b`, `401890bd` → 02. `64399c6b` (translation part) → 03. `a0bff188` → 04 (parsing), 05 (animation memory); its preview and card icon parts are n/a. `14f2b0f0` → 05 (pictures), 06 (work per frame). `5d275d39` → 07 (attachment marks, previews), 15 (own notes chat). `2a92ca37` → 08. `d9e31026` → 09. `ed62562d` → 10. `8f7d6a7b` → 11. `de579985` → 12. `3a639aad` (click in the stream) → 13, its system link handler → 16. `72974cdc` → 14.

**Another spec.** `4fe603c1`: teams-edit-keeps-content.

**Owner decision.** `c3b865bf` person card on hover, `2d3cb4b3` copy message text, `bf9f97f2` and `e3e11917` Arabic and Hebrew text.

**Live check first.** `87892d78` dictation into the composer, `32061fc6` smooth list scrolling.

**Already.**

| Commit | Why |
| --- | --- |
| `777ffb69` | Only `http` and `https` leave the **Hub**; no Office or mail link does |
| `10d669a3` | Read is sent on opening and sending, not when a message arrives |
| `63b46cbf` | Every message is aligned left |
| `4d5feb82` | Card JSON is only read, never written |
| `85459767` | History loads and is parsed on a worker |
| `afe2d510` | New messages load in the background; no prebuilt rows exist |
| `754d76d9` | Empty Personal names and mail addresses come from the short profile |
| `7b58b9a5` | The same lookup fills the mail address; the **Person** has no organisation field |
| `3ffd87db` | Without a **Session** nothing repaints until an answer arrives |
| `b5b3f72a` | The background walk reads the list to its end; pinned rows never age out |

**n/a.**

| Commits | Missing surface |
| --- | --- |
| `9eea8306`, `a16bb837`, `5d3435d2`, `b96ee7b4`, `1f16c778`, `4b62ce13`, `1aa93a7d`, `e8743247`, `d17ad4a3` | The composer is plain text: no formatted paste, lists, tables, or typed links |
| `c375a5e6`, `8af86ce5`, `2ad43337` | No mention picker, no mention tokens |
| `6d3da203`, `d9c371d2`, `6eef0a17` | No attachments |
| `7c22d7a6` | No date picker for a **ScheduledMessage** |
| `a7fd3fbb`, `e631ee35`, `c38b7398` | No table grid, no text selection |
| `23712bb3`, `439501fa`, `0834e3cc` | No faces on reactions, no custom emoji pictures |
| `52339457`, `7df21946` | No message search |
| `178dca0c`, `e89d33b9`, `60e1dc9f`, `3b56f937` | No downloads, Shared tab, or file preview |
| `3c94707e`, `71c5b2e6`, `b6e889a0`, `a1a1a2a4`, `69052631` | No share bar window, focusable dock buttons, people list, zoom of shared content, or captions |
| `8bb82f43` | No start-up channel; a file lock keeps one instance |
| `ad69bd0a` | Desktop notifications have no buttons and none report a status change |
| `1fbdb64f` | No profile cache shared by several **Account**s |
| `07ec605a` | No directory profile card |
| `fb23d402` | Empty commit after `bf9f97f2` |

## Later waves

Tickets 23 to 37 come from the verdicts of [wave 3](../teams-engine-upstream-wave-3/spec.md). The verdict of every other commit of that wave stands in the [ledger](../../../vendor/teams-engine/UPSTREAM_LEDGER.md) under «Areas».

## Further Notes

Found while reading, not part of the wave and not ticketed here:

- **Order of CodeBlocks.** On sending, all words are merged first and every **CodeBlock** follows after them.
- **Muted Conversations** make no sound but may still raise a desktop notification.
- `docs/FEATURES.md` names link previews; the **Hub** draws none.
