# Feature Spec: Google Session Renewal

**Status:** ready-for-agent

## Problem Statement

A Google **Account** stops syncing every few days. Google answers the refresh with HTTP 400 `invalid_grant` ("Token has been expired or revoked"). The **Hub** shows that answer as raw JSON in the calendar's red sync notice on every sync. The **Settings** row says «Sync-Fehler», which does not say that a new sign-in fixes it. «Erneut anmelden» on a Google **Account** asks for a pasted refresh token. No user has one, so the only way back is to disconnect the **Account** and connect a new one.

The usual cause sits outside xbabel. Google issues refresh tokens that expire after 7 days to an OAuth client whose consent screen is external and in the publishing status «Testing», unless the client asks only for name, email, and profile. The Calendar scope is outside that exemption. The token response does not say so: `refresh_token_expires_in` is set only when the user grants time-based access. A diagnosis on 2026-12-08 measured a grant that failed 7 days and 12 hours after it was stored.

## Solution

When Google refuses a Google **Account**'s grant, the **Hub** says in plain words that the Google sign-in has expired. **Settings** marks that **Account** «Anmeldung nötig» / "Needs sign-in". The cached **UnifiedEvent**s stay. «Erneut anmelden» on a Google **Account** opens the same browser sign-in that connecting uses. It keeps the **Account** id, its **CalendarSource**s, and the OAuth client id and secret, and replaces only the grant. The grant records when it was granted. When Google refuses a grant that is at least 7 days old, the notice names the «Testing» publishing status as the likely cause and says how to publish the OAuth client.

## User Stories

1. As a user, I want an expired Google sign-in to read as "Google sign-in expired" and not as a JSON body, so that I know what happened without reading an OAuth error.
2. As a user, I want the notice to name the Google **Account**'s identity, so that I know which **Account** to sign in again when I have more than one.
3. As a user, I want the notice to tell me that «Erneut anmelden» in **Settings** fixes it, so that I know the next step.
4. As a user, I want the **Settings** row of that **Account** to read «Anmeldung nötig» / "Needs sign-in", the way a Teams **Account** does, so that the list shows which **Account** needs me.
5. As a user, I want the cached **UnifiedEvent**s of that **Account** to stay visible while the sign-in is expired, so that my calendar does not go empty.
6. As a user, I want other Google refresh failures (network, HTTP 5xx, invalid client) to keep their current diagnostic text, so that a real outage is not disguised as an expired sign-in.
7. As a user, I want «Erneut anmelden» on a Google **Account** to open the Google sign-in in my browser, so that I do not need a refresh token.
8. As a user, I want that sign-in to reuse the OAuth client id and secret stored with the **Account**, so that I do not type them again.
9. As a user, I want a successful sign-in to keep the **Account** id, its label, its **Context**, and every **CalendarSource** with its color and default, so that nothing else changes.
10. As a user, I want the expired notice to disappear after a successful sign-in, so that the **Hub** does not keep showing an error that is fixed.
11. As a user, I want a cancelled or failed browser sign-in to leave the old grant in place and to say why it failed, so that a mistake does not lose my **Account**.
12. As a user, I want the Google **Account** card to show no secret text field, so that I am not asked for something I do not have.
13. As a user, I want a CalDAV **Account** to keep its password field for «Erneut anmelden», so that this change does not touch other **Provider**s.
14. As a user, I want a grant to remember when it was granted, at connect and at sign-in again, so that the **Hub** can tell how old it was when Google refused it.
15. As a user, I want a refused grant at least 7 days old to name the OAuth consent screen status «Testing» and the step "publish the app in the Google Cloud Console", so that I can stop the weekly expiry for good.
16. As a user, I want a refused grant younger than 7 days to say that access was revoked, without the «Testing» hint, so that the hint is not wrong.
17. As a user, I want a grant stored before this change, without a grant time, to show the plain expired notice, so that old **Account**s keep working.
18. As a user, I want every new sentence in both **InterfaceLanguage**s, with Swiss spelling in German, so that the notice matches the rest of the **Hub**.
19. As a user, I want no refresh token, access token, or client secret in the notice, in config, in SQLite, or in a **DiagnosticEvent**, so that the grant stays in the OS keyring.

## Implementation Decisions

- **Classifying the refusal belongs to the Google Provider.** `xbabel-calendar` exposes one function that tells whether a Google sync error message is a refused grant: the token refresh answered HTTP 400 with OAuth error `invalid_grant`. The **Hub** asks that function and does not parse Google's message itself. Other refresh failures are not a refused grant.
- **The Hub records an expired Google Session per Account.** When the shell applies a fetched sync, and when the **Hub** syncs itself, every error from a Google **CalendarSource** that the Provider classifies as a refused grant marks that **Account**'s Google **Session** as expired, together with the sync time. A later sync without that error for the **Account** clears the mark. A successful sign-in again clears it at once.
- **One Hub method shapes a sync error for the shell.** The calendar notice and the **Settings** error banner both ask the **Hub** for the shown line of a sync error. For an expired Google **Session** the line is the plain expired sentence with the **Account** identity and the «Erneut anmelden» step. Every other error keeps today's shown message.
- **Status.** The **Settings** status of an **Account** with an expired Google **Session** is the warning «Anmeldung nötig» / "Needs sign-in", the same words and level Teams uses. It takes precedence over «Sync-Fehler» for that **Account**.
- **Sign in again for Google is a browser sign-in.** The re-authentication form of a Google **Account** is a browser sign-in, not a secret field. The **Hub** hands the shell the stored client id and client secret for that **Account**. The shell runs the same loopback PKCE sign-in that connecting runs, so the browser sign-in exists once and both connecting and sign-in again call it. The **Hub** commit takes the new refresh token and the grant time and replaces only those fields of the stored grant. It refuses an **Account** that is not Google. CalDAV and other secret **Account**s keep the secret field.
- **Grant time.** The stored Google grant gains an optional grant time in epoch seconds. Connecting and sign-in again set it. A stored grant without it still parses. The **Hub** controller takes that time as a parameter and does not read the wall clock (controller wall-clock guard, ADR-0033).
- **Age hint.** When a refused grant has a grant time, the **Hub** compares it with the sync time of the refusal. At 7 days or more the line names the «Testing» publishing status and the publish step. Under 7 days the line says the access was revoked. Without a grant time the line is the plain expired sentence.
- **Frozen file.** `settings_accounts.rs` is frozen. Re-authentication (availability, form, commit, grant replacement) moves into a child module of it before it changes. Its methods keep their names on `HubController`.
- **No new ADR.** The behavior follows **Account**, **Session**, and **Settings** as defined, and ADR-0004 keeps the grant in the OS keyring.

## Testing Decisions

A good test drives `HubController` the way the shell does and asserts what the **Hub** returns: the shown sync-error line, the **Settings** status, the re-authentication form, and the keyring grant after a commit. It does not open a browser, bind a port, or call Google.

- **Provider seam (`xbabel-calendar`):** the refusal classifier, fed the error that the real refresh returns from a local HTTP server answering 400 `invalid_grant`, and fed the errors for HTTP 401, 500, and a network failure. Prior art: `crates/xbabel-calendar/tests/google_provider.rs`.
- **Hub seam:** `apply_fetched_sync` with a `SourceSyncError` built from the classifier-positive message, then the shown line, the status, and the clearing. Re-authentication form and commit against the in-memory secret store. Prior art: `controller/settings_accounts_tests/reauth.rs`, `controller/tests/calendar.rs`.
- The shell wiring (calendar notice, **Settings** banner, the «Erneut anmelden» button) is named in a checkbox and calls the **Hub** methods above. It is not a second automated seam.

## Out of Scope

- Publishing the OAuth client in the Google Cloud Console. That is a manual step for the person who owns the client. The **Hub** only names it.
- Warning before the grant expires. Google's token response does not reveal the «Testing» status.
- Opening the browser sign-in without the user pressing «Erneut anmelden».
- Refresh failures of Outlook, CalDAV, Teams, or Google People. Teams keeps «Anmeldefenster öffnen».
- Changing the OAuth scope, the PKCE flow, or the loopback listener.
- Backing off or stopping the sync of an expired **Account**. The sync keeps trying and the cache stays.

## Further Notes

- Glossary: **Account**, **Session** (a Google **Session** is the OS-keyring grant), **Settings**, **CalendarSource**, **UnifiedEvent**, **InterfaceLanguage**, **Provider**, **DiagnosticEvent**.
- ADR-0004: secrets stay in the OS keyring. ADR-0033: the controller takes time as a parameter.
- Google documentation, "Refresh token expiration": a project with an external consent screen in «Testing» "is issued a refresh token expiring in 7 days, unless the only OAuth scopes requested are a subset of name, email address, and user profile".
- Origin: the earlier spec [`settings-account-lifecycle`](../settings-account-lifecycle/spec.md) asks «Erneut anmelden» to reuse the **Provider**'s connect fields. For Google that is the browser sign-in, which this spec delivers.
