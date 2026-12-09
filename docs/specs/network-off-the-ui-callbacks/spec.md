# Feature Spec: Network Work Leaves the UI Callbacks

**Status:** ready-for-agent. Seven tickets under `issues/`: 01 ∥ 02 ∥ 04, 02 → 03, 01 ∥ 04 → 06 → 07, then 01–04 and 06 → 05. 06 comes from the acceptance run of 05, 07 from the measurement in 06 (2026-12-09).

Follows [network-off-the-hub-tick](../network-off-the-hub-tick/spec.md), whose ticket 05 left this gap.

## Problem Statement

The one-second tick no longer stalls the **Hub**. Some UI callbacks still do. They are the code that runs when a background job reports back to the window. A few seconds after start, and again with every sync, the window freezes for a quarter to more than half a second.

Measured on 2026-12-09 with `scripts/dev/frame-budget.sh 3 3` and temporary probes:

| Work in a UI callback | When | Cost per run |
| --- | --- | --- |
| Fetching every **AddressBookSource** and **MailSource** (Graph, Google, CardDAV, IMAP) after the calendar sync lands | at start, then every sync interval and on «Jetzt synchronisieren» | 552–625 ms |
| Reading the signed-in user's own Teams Org **Presence** when the Org **Conversation** list attaches | at start and after every Org **Session** reconnect | 266 ms (timeout 5 s) |
| Publishing the **Presence** chosen in the tray to each publishing **Account** | on every tray choice | one HTTP round trip per **Account** (timeout 5 s) |
| Reading a fresh Graph access token from the Teams **Session** page after Outlook rejects an expired one | when Outlook reports a token lifetime error | one DevTools read per **Account**, up to seconds |

The calendar half of the sync already fetches in the background and only applies its result in the callback. The mail half does not follow that shape.

## Solution

No UI callback waits on the network, a Teams **Session** page or the OS keyring. Each piece of work above starts in the background and the **Hub** applies its finished result, the way the calendar sync and the tick already do. The mail sync splits into a background fetch and an ingest into the **Person** index, and it runs alongside the calendar fetch instead of after it. The own Org **Presence** arrives after the **Provider** attaches. A tray choice shows at once and is published in the background. A token renewal after an Outlook error reads the page in the background and fetches that calendar again once the token lands.

## User Stories

1. As a user, I want the **Hub** to stay responsive while my mail and address books sync, so that a sync never freezes the window.
2. As a user, I want mail and calendar to sync side by side, so that my **MailMessage**s do not wait for a slow calendar.
3. As a user, I want «Jetzt synchronisieren» not to start a second sync while one is running, so that a double click does no double work.
4. As a user who removes or disables an **AddressBookSource** or **MailSource** while it syncs, I want its results dropped, so that a removed source does not come back into my **Person**s.
5. As a user, I want a mail sync error to show the same notice as today, so that I still learn which source failed.
6. As a user with a Teams Org **Account**, I want the **Hub** to stay responsive while my Org **Session** connects, so that the start does not freeze the window.
7. As a user with a Teams Org **Account**, I want the tray to show my own Org **Presence** once Teams reports it, so that the tray stays honest after a short wait.
8. As a user, I want my tray **Presence** choice to show at once, so that the click feels immediate.
9. As a user, I want my tray choice to fall back to none with a notice when every **Account** rejects it, so that the tray never claims a **Presence** nobody published (as today).
10. As a user who clicks two **Presence** choices quickly, I want the last one to win, so that a late answer for the first does not overwrite my second.
11. As a user whose Outlook token expired, I want the calendar to recover in the background, so that the renewal never freezes the window.
12. As a user, I want my Graph access token never written to a file, so that the zero-token rule holds (ADR-0004, ADR-0018).
13. As a developer, I want `scripts/dev/frame-budget.sh 3 3` to report no gap over 100 ms from the first second on, with a live Teams Org **Account** and a mail source, so that I can prove the **Hub** stays responsive.
14. As a developer, I want the rule written in `CODING_STANDARDS.md`, so that the next callback does not bring the stall back.

## Implementation Decisions

- **One rule for the UI.** No network call, Teams **Session** page read or OS keyring read runs on the UI side of the **Hub**, neither on the tick nor in a callback. The **HubController** starts background work and applies finished results. `CODING_STANDARDS.md` records this; there is no ADR, because the rule is easy to reverse and has no real counter-position.
- **Mail fetch and ingest.** `xbabel-mail` splits each sync into a fetch that takes the source configs and a secret store and returns entries, messages and errors, and an ingest that writes them into the `PersonMailIndex`. The fetch runs in the background with its own `OsKeyringSecretStore`, as the calendar fetch does. The ingest runs in the callback. The index never leaves the UI side.
- **Mail beside calendar.** One sync starts the calendar fetch and the mail fetch together. Each result is applied when it lands. The sync counts as running until both have landed, so «Jetzt synchronisieren» does not start a second one. The mail sync clock (`last_mail_sync_epoch_secs`) moves when the mail result is applied.
- **Sync state in the Hub.** Whether a sync runs and which half has landed moves from the view (`sync_in_flight`) into the **HubController**, so the **Hub** seam reaches it. The view only runs the two fetches on the background executor and hands each result to the **Hub**.
- **Removed sources.** The ingest drops the results of every **AddressBookSource** and **MailSource** that is no longer configured or no longer enabled when the result lands.
- **Own Org Presence.** The Org **Presence** **Provider** attaches at once with an unknown own **Presence**. The own **Presence** read starts in the background and the **Hub** takes it on a later tick, with the begin / pending / take shape of [network-off-the-hub-tick](../network-off-the-hub-tick/spec.md).
- **Tray choice.** A tray choice sets the shown choice at once and starts one background publish per publishing **Account**. When all publishes have answered, today's rule applies: at least one accepted keeps the choice; all rejected clear it and show the existing notice. Each choice carries a sequence number; the answers of an older choice are dropped.
- **Token renewal after an Outlook error.** An Outlook token lifetime error starts a background Graph token read for that **Account** through the Teams **Session** page reader from [network-off-the-hub-tick](../network-off-the-hub-tick/spec.md). The token is installed when it lands, under the same write-only-on-change rule, and the calendar fetch for that **Account** runs again in the background.

## Testing Decisions

- A good test drives the **HubController** the way the shell does (a sync, a tray choice, a live Teams event, the tick) and asserts what the user sees: the **Person**s, the notice, the tray choice, the keyring. It never asserts on private fields.
- **Mail seam in `xbabel-mail`.** The fetch runs against the existing fake `ImapMailbox` and `CardDavDirectory` and returns entries and errors without touching an index. The ingest takes a fetched result and a set of live source ids and drops the rest.
- **Hub seam for the sync.** A test starts a sync with a mail fetch that holds, asserts that the calendar result applies before the mail result lands, that a second «Jetzt synchronisieren» starts nothing, and that a source removed meanwhile adds no **Person**.
- **Hub seam for Presence.** The `OrgPresencePublisher` already takes a `CardTransport` factory. A fake transport that counts and holds proves that attaching the Org list and a tray choice return without waiting, that the own **Presence** shows after the read lands, that all-rejected clears the choice, and that an older choice's late answer changes nothing. Prior art: `chats/tests/presence_publication.rs`.
- **Hub seam for the token renewal.** The fake Teams **Session** page reader from the last spec holds its token read; the callback returns without waiting and the calendar fetch runs again once the token lands. Prior art: `controller/tests/teams_graph_tokens.rs`.
- **Acceptance.** `scripts/dev/frame-budget.sh 3 3` with a live Teams Org **Account** and at least one enabled mail or address book source reports zero gaps over 100 ms, including the first ten seconds. A second run clicks «Jetzt synchronisieren» once while it measures. Both need a real **Session**, so they run by hand, not in CI.

## Out of Scope

- A mechanical guard against network calls on the UI side. `CODING_STANDARDS.md` states the rule; review enforces it.
- Moving the `PersonMailIndex` itself into the background.
- Settings draws of about 19 ms (p50). They are drawing cost, not a stall.
- Teams Personal **Presence** publishing, which ADR-0027 still skips.

## Further Notes

- The probes that attributed the two gaps were tagged `DEBUG-r9` and `DEBUG-r10` and removed again. With `DEBUG-r10` the 266 ms of `refresh_own_presence` sat inside the `OrgChatAttached` live event; `sync_call_pictures` cost 0.0 ms.
- `FEATURES.md` named the Teams gap «connecting a Teams Personal **Session**». The probe shows it is the Org list attaching, so this spec corrects that.
