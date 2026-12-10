# Feature Spec: Teams Library Provider

**Status:** ready-for-agent. Ticket 15 (Personal history oldest first, bug of 2026-12-10) is open for its manual check.

## Problem Statement

Teams chat, directory lookup, and calls still reach the user through a Chromium page bridge, or not at all. Channels, files, cards, reactions, and native meetings stay outside the **Hub**, while the in-tree Teams Engine libraries already speak those Teams behaviours. A personal Microsoft account cannot use the work path, so it needs its own **Session** without a second application window.

## Solution

The **Hub** remains the only window. One Teams **Provider**, compiled from the in-tree Teams Engine libraries `session`, `chatsvc`, and `calling`, serves both Teams **Account**s at once. An Org **Account** gets **Conversation**s, a separate **Channel** list, **Presence**, rich messages, and **Call**s, including a scheduled Teams meeting. A Personal **Account** gets list, history, send, and **DirectoryPerson** search on `teams.live.com`. Anything Personal has not captured yet fails in the open instead of scraping the page. Meet, Zoom, Jitsi, Nextcloud Talk, and BigBlueButton stay on the **MeetingStage**.

## User Stories

1. As a user, I want Teams chat, directory lookup, and **Call**s inside the **Hub**, so that I do not keep a second Teams application open.
2. As a user, I want my Org **Account** and my Personal **Account** signed in together, so that work and personal stay side by side.
3. As a user, I want each **Account** to keep its own **Session**, so that signing into one does not restart the other.
4. As a user, I want sign-in to stay a headless browser **Session** that only shows a window when Teams asks me to sign in, so that tokens never land in config, logs, or the Hub database.
5. As a user, I want the **Context** filter to hide Org rows in Personal and Personal rows in Work, so that the inbox matches the calendar.
6. As a user, I want every Teams row to show its **Account** badge, so that I can tell work from personal in All.
7. As a user, I want **Conversation** summaries cached locally, so that the list is visible before the network answers.
8. As a user, I want opening a **Conversation** to show its latest messages once the **Session** is up, so that I can read the **Conversation** in the **Hub**.
9. As a user, I want to send plain text in an open **Conversation**, so that a reply does not leave the **Hub**.
10. As a user, I want a failed send to keep the cached list and show the error, so that a down **Session** does not wipe the inbox.
11. As a user, I want opening a **Conversation** to mark it read, so that the unread badge clears after I have seen it.
12. As a user, I want quiet hours to suppress sound and desktop notification while the unread badge still rises, so that after-hours chats stay quiet and visible.
13. As a user, I want Org **Channel**s in their own list beside **Conversation**s, so that a channel is not pretending to be a chat row.
14. As a user, I want that **Channel** list empty in the Personal **Context**, so that Teams Free does not show work channels.
15. As a user, I want a **Channel** to show its posts and replies, so that I can read the **Channel** the way Teams does.
16. As a user, I want to send a message in a **Channel**, so that a reply posts from the **Hub**.
17. As a user, I want a file on a message to show as part of that message, so that I can see what was shared without a separate files area.
18. As a user, I want an adaptive card to render on its message, and its action to run or fail in the open, so that the card is usable from the **Hub**.
19. As a user, I want to add and remove a reaction on a message, so that I can respond without a full reply.
20. As a user, I want to insert a GIF into a message, so that the composer matches Teams.
21. As a user, I want to edit my own message and see that it was edited, so that a fix does not require a second message.
22. As a user, I want to soft-delete a message and undo that delete, so that a mistake can come back.
23. As a user, I want a typing hint on the open **Conversation** or **Channel**, so that I can see that someone is writing.
24. As a user, I want a read receipt on my message when the other person has read it, so that I know it landed.
25. As a user, I want to time a send as a **ScheduledMessage** on a **Conversation** or **Channel**, so that it goes out later without my sitting there.
26. As a user, I want a **ScheduledMessage** to be held by Teams and sent at that time even if the **Hub** is closed, so that the clock does not depend on my machine.
27. As a user, I want to cancel a **ScheduledMessage** before it sends, so that I can take it back.
28. As a user, I want a **ScheduledMessage** kept apart from a **DraftProposal**, so that a Babelfish suggestion is never a timed send.
29. As a user, I want **Presence** for the Org **Account** and for a **Participant** while that **Session** is up, so that I can see who is available.
30. As a user, I want **Presence** to stay on its last cached value when the **Session** is down, so that the list does not pretend to be live.
31. As a user, I want people search on the Org **Account** to return **DirectoryPerson** hits, so that I can start a chat with someone in the directory.
32. As a user, I want people search on the Personal **Account** to return **DirectoryPerson** hits, so that New chat and Jump work for Teams Free.
33. As a user, I want opening a **DirectoryPerson** to start a **Conversation** with a **Participant**, so that the hit becomes a chat.
34. As a user, I want a **DirectoryPerson** whose email matches a **Person** to stay a **DirectoryPerson**, with the linked **Person** only shown beside it, so that search does not invent an address-book entry.
35. As a user, I want a failed search to show the error and leave my lists in place, so that a down directory does not clear the **Hub**.
36. As a user, I want to place a 1:1 **Call** from an Org **Conversation**, with audio, video, and screen share, so that the call stays in the **Hub**.
37. As a user, I want to place a **Call** from a group **Conversation**, so that a group call uses the same surface.
38. As a user, I want joining a scheduled Teams meeting on the Org **Account** to open a **Call**, so that the meeting is not a browser **MeetingStage**.
39. As a user, I want that **Call** to show tiles, the shared screen, answer, reject, hang up, and mute in the **Hub** window, so that I can run it without a second window.
40. As a user, I want **Conversation**s and **Channel**s to stay readable beside an active **Call**, so that I can keep reading while I talk.
41. As a user, I want only one active **Call** per **Account**, so that two media sessions do not fight over one **Session**.
42. As a user, I want an incoming **Call** on a busy **Account** to be shown, so that I can choose it.
43. As a user, I want accepting that incoming **Call** to end the active one, so that the new **Call** takes the **Account**.
44. As a user, I want rejecting that incoming **Call** to leave the active one running, so that a refusal does not drop the meeting I am in.
45. As a user, I want the other **Account** to keep working while one **Account** is in a **Call**, so that personal chat survives a work meeting.
46. As a user, I want an incoming **Call** to show even during quiet hours, with only the ring and the desktop notification suppressed, so that I can still answer.
47. As a user, I want a Teams join on a Work **UnifiedEvent** to use the Org **Account**, and a Personal **UnifiedEvent** to use the Personal **Account**, so that the existing context rule still picks the **Session**.
48. As a user, I want Meet, Zoom, Jitsi, Nextcloud Talk, and BigBlueButton to keep opening a **MeetingStage**, so that those platforms do not pretend to be a Teams **Call**.
49. As a user, I want a Personal Teams meeting to stay a **MeetingStage**, so that I can still join before Personal calling is captured.
50. As a user, I want Personal list, history, send, and **DirectoryPerson** search to work on `teams.live.com`, so that Teams Free is a real **Account**.
51. As a user, I want Personal **Presence**, reactions, files, cards, GIFs, edit, delete, typing, read receipts, **ScheduledMessage**s, **Channel**s, and **Call**s to fail in the open, so that an uncaptured route is not invented or scraped.
52. As a user, I want a failure from chat or calling to be shown, with no page-bridge substitute, so that a broken library does not silently drive the Teams page.
53. As a user, I want the command palette to keep searching **UnifiedEvent**s only, so that this provider does not change keyboard search.

## Implementation Decisions

- **One Provider.** The Teams crate compiles in `session`, `chatsvc`, and `calling` from `vendor/teams-engine` (import SHA in `IMPORT_SHA`; ADR-0021). Org and Personal share that in-tree revision, including the vendored WebRTC patches `calling` needs. The upstream Teams application shell is not linked.
- **Contracts.** `ChatProvider`, `CallProvider`, and `PresenceProvider` grow to cover the stories above: **Channel** list, message parts (file, adaptive card, reaction, GIF), edit, soft-delete and undo, typing, read receipts, **ScheduledMessage** create and cancel, **DirectoryPerson** search, participant **Presence**, group **Call**, and meeting join as a **Call**. `place_call` on a conversation id is no longer the only way into a **Call**. IPC plugins keep compiling against the same contracts. A method a plugin does not implement fails with a clear unsupported error.
- **Personal gate.** The Personal **Session** uses page-fetch on `teams.live.com`. Rust does not hold consumer tokens. Only list, history, send, and people search succeed. Every other Personal operation returns the provider error for an uncaptured route.
- **Org path.** Org chat and calling use the work libraries. Tokens stay in the browser **Session**, never in config, logs, or SQLite.
- **Cache.** SQLite keeps **Conversation** and **Channel** summaries, and the last **Presence**. Message bodies, cards, files, GIFs, and tokens are not stored.
- **Call coordination.** The Hub holds one active **Call** per **Account**. Accept on a busy **Account** ends the active **Call** and then accepts. Reject leaves it. A Work **UnifiedEvent** still resolves to the Org **Account**, a Personal one to the Personal **Account**. A Personal Teams join still opens a **MeetingStage**. Other platforms stay on the **MeetingStage**.
- **Surface.** **Channel**s are a list beside **Conversation**s. An active **Call** is a surface in the same window. The page bridge is removed for the surfaces this **Provider** owns. It is not a fallback.
- **ScheduledMessage.** Create and cancel go through the chatsvc scheduled-draft operation. The Hub does not run its own send clock. A **DraftProposal** is unchanged and never becomes a **ScheduledMessage**.
- **DirectoryPerson.** Search results are not written as **AddressBookSource** entries. A matching email may be displayed as a link to an existing **Person**.

## Testing Decisions

One seam: the Teams **Provider**'s public behaviour through `ChatProvider`, `CallProvider`, and `PresenceProvider`. A fake transport stands in for `session`, `chatsvc`, and `calling`. Tests assert what the **Hub** can observe: lists, messages, errors, **Call** transitions, and search hits. They do not open a browser, parse a live Teams page, place a real call, or write a token to disk.

Prior art is the headless Hub tests that drive `FakeChat` and `FakeCall`, and the Teams adapter tests that already stand in for Chromium with a recording spawner. Those Hub tests stay on the fakes. This spec adds the provider tests against the fake transport, including the Personal gate, the single-**Call** rule, meeting join as a **Call**, **ScheduledMessage** create and cancel, and a **DirectoryPerson** that is not stored as a **Person**.

A good test fails when the observable result is wrong. It does not assert private fields of the Teams Engine library crates.

## Out of Scope

- The upstream Teams client window, a fork of that app, and an IPC plugin for this **Provider**.
- Personal **Presence**, reactions, files, cards, GIFs, edit, delete, typing, read receipts, **ScheduledMessage**s, **Channel**s, and **Call**s, until a capture marks each route researched.
- Page-bridge scraping as a fallback.
- Meet, Zoom, Jitsi, Nextcloud Talk, and BigBlueButton as native **Call**s.
- PSTN, a dial pad, and editing one's own **Presence**.
- Guest-org restart, upstream Teams MCP, and replacing the **Hub** calendar.
- Command-palette search over chats.
- The Hub surface visual system (ADR-0017). This spec places lists and the **Call** surface. It does not restyle the shell.
- Turning a **DirectoryPerson** into an **AddressBookSource** entry.

## Further Notes

- ADR-0018 is the product-behaviour record; **ADR-0021** owns in-tree Teams Engine wiring. ADR-0003 still sends non-Teams meetings to the **MeetingStage**. ADR-0004 still forbids Teams tokens on plain disk. ADR-0015 still owns headless sign-in.
- The specs `teams-chat-calls` and `teams-page-bridge` describe that bridge era. They stay as history. This spec replaces them for new work.
- Glossary terms added for this cut: **Channel**, **ScheduledMessage**, **DirectoryPerson**, **Presence**. **Call** now includes the group **Conversation** call and the scheduled Teams meeting.
