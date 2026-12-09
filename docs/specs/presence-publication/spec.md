# Feature Spec: Presence Publication to Teams Org

**Status:** done. Decision: [ADR-0031](../../adr/0031-org-presence-is-forced-availability.md).

## Problem Statement

The tray already offers one **Presence** choice for every **Account** that can publish it ([tray-window](../tray-window/spec.md), [ADR-0027](../../adr/0027-one-presence-choice-for-publishing-accounts.md)). No **Provider** can publish yet: `PresenceProvider::accepts_presence_choice` is `false` everywhere, so the submenu never appears for a real **Account**, and the end of a **Call** never restores the value from before it. A live Teams Org **Account** also starts as Offline in the **Hub** and stays there, because its own **Presence** is never read.

## Solution

The Teams Org **Provider** publishes a **Presence** choice through the Teams presence service the Teams client itself uses (`PUT presence.teams.microsoft.com/v1/me/forceavailability/`, `chatsvc::PresenceService::set_availability`). The request runs on the Org **Session** that is already up, with the presence scope that **Session** already holds. No token reaches the disk (ADR-0004 / ADR-0018). Microsoft Graph `setUserPreferredPresence` is not used: it needs a separate app registration and consent the **Session** does not have.

1. **Org Provider publication:** `TeamsOrgLibraryPresence` gains an optional `OrgPresencePublisher`. With one, `accepts_presence_choice` is `true` while the **Session** is connected. `accept_presence_choice` maps Available, Busy, Away, and Offline to the Teams forced availability of the same name, with no expiry, and waits for the answer. A non-2xx answer, a transport error, or no answer within 5 seconds is a rejection. On success `current_presence` reports the choice. InCall is never published; the **Call** owns it.
2. **Own Presence on attach:** the same publisher reads the **Account**'s own **Presence** once when the live Org **Session** attaches, so the tray mark follows what Teams reports instead of a placeholder Offline.
3. **Hub wiring:** when the live Org **ChatProvider** attaches (`OrgChatAttached`), the **Hub** takes its publisher and upgrades that **Account**'s Org **PresenceProvider**. The existing ADR-0027 rule (one choice, skip non-publishers, partial rejection, restore after the **Call**) then drives real network writes unchanged.

## Out of Scope

- Teams Personal (consumer) publication: the consumer presence endpoint is not researched. Personal **Account**s keep `accepts_presence_choice = false` and stay skipped, as ADR-0027 already allows.
- Slack, Matrix, Nextcloud Talk, and SIP publication.
- Expiry durations, Be right back, Do not disturb, and status notes (ADR-0027 rejected them for the tray).
- Live push of the **Account**'s own **Presence** after attach; the single read at attach plus each successful publication keep the mark.

## User Stories

1. As a user with a live Teams Org **Account**, I want the tray **Presence** submenu to appear, so that I can choose my availability without opening Teams.
2. As a user, I want Available, Busy, Away, or Offline from the tray to change what my colleagues see in Teams, so that the choice is real.
3. As a user, I want the tray mark to show what Teams reports for my **Account** when the **Session** comes up, so that the **Hub** does not claim Offline.
4. As a user, I want a failed or slow Teams answer to count as a rejection with the existing error sentence, so that a network fault is not drawn as success.
5. As a user, I want my value from before a **Call** to go back to Teams when the **Call** ends, so that Teams does not keep a stale availability.

## Tickets

- [01: Org Provider publishes a Presence choice](issues/01-org-provider-publishes-presence.md)
- [02: Hub attaches the live Org publisher](issues/02-hub-attaches-live-org-publisher.md)
