# Feature Spec: Network Work Leaves the Hub Tick

**Status:** done. Six tickets under `issues/`: 01 ∥ 02 ∥ 03 ∥ 04 ∥ 06 → 05. The gap left after 05 lies outside the tick and is tracked in [FEATURES](../../FEATURES.md).

Follows [conversation-list-web-parity](../conversation-list-web-parity/spec.md) and [ADR-0033](../../adr/0033-conversation-list-follows-the-teams-web-window.md).

## Problem Statement

The **Hub** freezes for a second or more several times a minute. Clicks, scrolling and typing stop answering, then catch up. It happens in every section, with or without a **Conversation** open.

Measured on 2026-12-09 with `scripts/dev/frame-budget.sh 3 3`: drawing a frame costs 4–11 ms (p95), but 16–22 gaps of more than 100 ms between frames fall in 81 s. Every gap is network or browser work that the one-second tick does while it holds the **Hub** window:

| Work in the tick | How often | Cost per run |
|---|---|---|
| Reading the Graph access token from each running Teams **Session** page, then writing it to the OS keyring | every 15 s, per Teams **Account** | 250–515 ms |
| Probing each Teams **Session** page for its health | every 15 s, per Teams **Account** | 3–10 ms, up to 300 ms |
| Walking the Org **Conversation** archive again after every inbox refresh, one network page per tick | about 6 pages every 15 s | 450–1200 ms per page |
| Reading the Teams Personal call page for an incoming ring and for a call end (found after tickets 01–04) | every 15 s | 1.1–6.3 s |
| Asking Slack for each **Conversation**'s latest message while the list sorts | on every frame that draws the list, per Slack **Conversation** | one HTTP round trip each |

ADR-0033 kept the archive walk «because it is cheap». Measured, it is 3–7 s of network time every 15 s, all of it on the tick.

## Solution

The tick never waits on the network or on a Teams **Session** page. Each piece of work above starts in the background and the tick takes its finished result, the way the inbox refresh and the **Presence** reads already do. The Graph access token reaches the keyring only when it changed. The archive walk runs as one background walk whose result the **Hub** takes as one list, and the recheck that prunes **Conversation**s the **Provider** no longer lists runs at most every five minutes. Slack sorts by an activity time it already holds.

## User Stories

1. As a user, I want clicks, scrolling and typing to answer at once in every section, so that the **Hub** does not feel sluggish.
2. As a user, I want the **Hub** to stay responsive while my Teams **Session**s refresh their Graph access, so that a background refresh never freezes the window.
3. As a user, I want the **Hub** to stay responsive while it checks whether my Teams **Session**s are healthy, so that a slow Teams page does not freeze the window.
4. As a user, I want a Teams **Session** that stopped working to show as such within one more 15-second round, so that the health badge stays honest.
5. As a user, I want the **Hub** to stay responsive while it walks my older Org **Conversation**s, so that a long archive never freezes the window.
6. As a user, I want the older Org **Conversation**s to appear together once the walk is done, so that the list does not reshuffle page by page.
7. As a user, I want a **Conversation** that Teams no longer lists to leave the **Hub** within five minutes, so that the list still follows the web client (ADR-0033).
8. As a user, I want «Weitere laden…» to keep the window responsive while the next page loads, so that asking for more never freezes the **Hub**.
9. As a user with a failed archive page, I want the **Conversation**s already listed to stay, so that a network error does not empty my list.
10. As a user with a Slack **Account**, I want the Chats list to sort without asking Slack once per **Conversation**, so that the list draws at once.
11. As a user with a Slack **Account**, I want a Slack **Conversation** whose activity time is unknown to stay listed, so that nothing vanishes for lack of a timestamp.
12. As a user, I want my Graph access token never written to a file, so that the zero-token rule holds (ADR-0004, ADR-0018).
13. As a developer, I want `scripts/dev/frame-budget.sh 3 3` to report no gap over 100 ms with a live Teams Org **Account**, so that I can prove the **Hub** stays responsive.

## Implementation Decisions

- **One rule for the tick.** No **Provider** method that reaches the network and no Teams **Session** page read runs on the one-second tick. The tick starts background work and takes finished results; it never waits for them.
- **The existing begin / pending / take shape.** Background work follows the contract the inbox refresh already uses (`begin_background_inbox_refresh`, `background_inbox_refresh_pending`, `take_background_inbox_refresh`). The **Provider** or the Teams **Session** manager starts its own background work. A `ChatProvider` is not `Send`, so there is no shared **Hub** worker.
- **A replaceable Teams Session page reader.** The Teams **Session** manager reads a running **Session**'s page through one reader for the Graph access token and the health probe. Production uses the DevTools reader that exists today. Tests install a reader that counts its calls and answers or holds. This is the one new seam.
- **Graph access token.** The tick starts a background token read per running Teams **Session** and takes the finished tokens on a later tick. The **Hub** writes a token to the keyring only when it differs from the last token it wrote for that **Account** in this run; it keeps that comparison value in memory, never on disk. A read that finds no token deletes the keyring entry, as today. The token refresh moves from the view into the **HubController**, so the **Hub** seam reaches it.
- **Session health.** The tick starts a background health probe per running Teams **Session** and applies the health from the last finished probe. A probe still running when the next round starts is not started twice.
- **The archive walk.** The **Provider** walks every older page in the background and the **Hub** takes the rows of the whole walk in one result, then applies the hidden rule, the 183-day window and the prune of unseen **Conversation**s once. The first walk after start runs as today, only in the background. «Weitere laden…» starts the same background work for the next page of each **Account** that has one.
- **Archive recheck cadence.** An inbox refresh no longer restarts the recheck walk. The recheck that prunes **Conversation**s the **Provider** no longer lists runs at most every 300 ticks (five minutes), counted in ticks, not by the wall clock.
- **A failed page.** A failed page in the background walk ends that walk and keeps every **Conversation** already listed. A gated failure drops the recheck as today.
- **Slack activity.** Slack keeps an activity time per **Conversation** from data it already fetched: the list row's update time when the row has one, otherwise the newest message the **Hub** already read for that **Conversation**. Sorting reads only that. A **Conversation** with no known time sorts after those with one and stays listed.
- **ADR-0033 stays.** The **Hub** still walks the Org archive. ADR-0033 records the measured cost and the new cadence.

## Testing Decisions

- A good test drives the **HubController** the way the shell does (the one-second tick, the inbox refresh, a click on «Weitere laden…») and asserts what the user sees: the list, the health badge, the keyring. It never asserts on private fields.
- **Hub seam with a counting fake ChatProvider.** The fake counts calls to its network methods (`load_more_conversations`, `latest_message_epoch_secs`, `conversation_list`) and can hold its background work open. A test runs ticks and asserts that no network method ran on a tick and that the list changes only when the background result is taken. Prior art: `chat_list_provider_reads.rs` (the counting `ChatProvider`), the background inbox refresh tests.
- **Hub seam with a fake Teams Session page reader.** A test runs the reminder round and asserts that the reader ran in the background, not on the tick, that two equal tokens write the keyring once, and that a health change shows one round later. Prior art: `CountingSecretStore` in `settings_accounts_tests/reauth.rs`.
- **Provider seam for Teams Org.** The background walk follows `backwardLink` pages against a recorded `ChatListing` fixture and returns their rows as one result.
- **Provider seam for Slack.** A Slack fixture server counts `conversations.history` requests; sorting a listed Slack **Account** makes none.
- **Acceptance.** `scripts/dev/frame-budget.sh 3 3` with a live Teams Org **Account** reports zero gaps over 100 ms. It needs a real **Session**, so it runs by hand, not in CI.

## Out of Scope

- The rail computing the visible **Conversation** list four times per frame (about 1.8 ms). It is not a stall.
- Background work for the CalDAV, Google and Outlook calendar sync, which already runs off the tick.
- A setting for the recheck cadence. Five minutes is a constant, like the 183-day window.
- Matrix and Nextcloud Talk. Neither does network work while sorting or on the tick today.

## Further Notes

- The measuring tool is `scripts/dev/frame-budget.sh` (`docs/agents/frame-budget.md`). It cycles the sections through `XBABEL_FRAME_PROBE` and reports frame cost and gaps per section.
- The step timings above were taken with temporary probes around each step of the 15-second round and removed again.
