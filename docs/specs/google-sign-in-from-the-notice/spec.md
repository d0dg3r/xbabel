# Feature Spec: Google Sign-In from the Notice

**Status:** ready-for-agent

Follows [google-session-renewal](../google-session-renewal/spec.md).

## Problem Statement

When Google refuses a Google **Account**'s grant, the **Hub** says so in the calendar's red sync notice and in a yellow banner on the **Settings** detail card. Neither has a button. The only «Erneut anmelden» sits at the end of the card's header row, which holds the badge, the name field, both **Context** buttons, the status, the identity, and every action without wrapping. In a normal **Settings** window that row runs past the card's right edge, so «Erneut anmelden» is cut off and hard to reach.

The notice also names the **Account** by its internal id (`google-2`). A Google **Account** connected without an email in its **CalendarSource**s has no identity, and the identity falls back to the id.

## Solution

Both notices carry a «Erneut anmelden» button that opens the Google browser sign-in for that **Account** at once. The calendar notice carries one button per expired Google **Account**. The detail card puts its actions on their own row under the header, and that row wraps. The expired line and the sign-in form name the **Account** by its Google email when one is known, otherwise by its **Account** name, never by its id.

## User Stories

1. As a user, I want a «Erneut anmelden» button inside the yellow banner of an expired Google **Account**, so that I fix it where I read about it.
2. As a user, I want a «Erneut anmelden» button in the calendar's red sync notice for each expired Google **Account**, so that I do not have to open **Settings** first.
3. As a user, I want that button to open the same browser sign-in as «Erneut anmelden» on the card, so that it behaves the same everywhere.
4. As a user, I want no button for an error that a sign-in does not fix, so that the button never promises something it cannot do.
5. As a user, I want every action of the **Account** card to stay visible and clickable in a normal **Settings** window, so that nothing is cut off.
6. As a user, I want the expired line to name my **Account** by its Google email or its name, not by an internal id, so that I know which **Account** it is.

## Implementation Decisions

- **The Hub decides which Account a notice offers a sign-in for.** A Google **Account** with an expired Google **Session** gets an offer. The calendar notice lists the offers in the order of the **Account**s in the configuration; each offer carries the **Account** id and the **Account** name. The detail card asks whether its **Account** has an offer.
- **The button is the existing action.** Its label is the «Erneut anmelden» action label, and a click runs the same browser sign-in path the card action runs.
- **The shown identity of an Account.** For the expired line and the re-authentication form, an identity that is only the **Account** id gives way to the **Account** name.
- **Layout is shell-only.** The card's actions move to their own wrapping row below the header. No **Hub** change.
- `settings_accounts.rs` is frozen; new **Hub** code goes to `google_session.rs` and `settings_accounts/reauthentication.rs`.

## Testing Decisions

- **Hub** tests at the `HubController` seam in `google_session_tests.rs` (offers, shown identity) and `settings_accounts_tests/reauth.rs` (form identity).
- The layout change has no **Hub** seam; it is checked by hand in a running **Hub**.

## Out of Scope

- Sign-in buttons for Teams, CalDAV, or other **Provider**s.
- Changing the wording of the expired, revoked, and «Testing» lines beyond the identity.

## Tickets

- [01: The expired line names the Account, not its id](issues/01-expired-line-names-the-account.md)
- [02: «Erneut anmelden» in both notices](issues/02-sign-in-button-in-the-notices.md)
- [03: The Account card's actions wrap below the header](issues/03-account-card-actions-wrap.md)
