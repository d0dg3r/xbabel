# Feature Spec: Settings Provider Forms

**Status:** ready-for-human («01–08 done, owner check 09»)

Follows [settings-studio](../settings-studio/spec.md), [settings-account-lifecycle](../settings-account-lifecycle/spec.md), [slack-readable-inbox](../slack-readable-inbox/spec.md), [ADR-0011](../../adr/0011-slack-chat-provider.md), and [ADR-0016](../../adr/0016-passphrase-sealed-hub-backup.md).

## Tickets

- [01: Catalog-driven connect form](issues/01-catalog-driven-connect-form.md) (`done`)
- [02: Slack connect form](issues/02-slack-connect-form.md) (`done`)
- [03: Matrix connect form](issues/03-matrix-connect-form.md) (`done`)
- [04: Talk, Teams, and plugin connect forms](issues/04-talk-teams-plugin-connect-forms.md) (`done`)
- [05: Calendar connect forms](issues/05-calendar-connect-forms.md) (`done`)
- [06: IMAP, CardDAV, and SIP connect forms](issues/06-imap-carddav-sip-connect-forms.md) (`done`)
- [07: Reauth field labels](issues/07-reauth-field-labels.md) (`done`)
- [08: Settings search for new labels](issues/08-settings-search-new-labels.md) (`done`)
- [09: Owner live check](issues/09-owner-live-check.md) (`ready-for-human`)

## Problem Statement

Connecting an **Account** in **Settings** still uses one shared form: name, URL, username, secret. The labels change with the **Provider**, the values often do not. A Slack connect can still show the Apple iCloud CalDAV address, a typed `oauth`, or a leftover `k`. Slack OAuth then asks for a client id and secret the form never showed. Matrix writes the first field as the device id and names the **Account** `Matrix · {MXID}`. Chat, mail, SIP, and Talk still wear the gold button «Connect & discover calendars». Color dots sit on every connect form and only ICS stores the chosen color. «Erneut anmelden» shows a fixed identity and an unlabeled secret box. The **Hub** looks as if every service were CalDAV with a different caption.

## Solution

Under **Settings → Accounts**, connecting and «Erneut anmelden» become one form per **Provider**. The catalog keeps the same 14 types, grouped as Chat, Calendar, Mail, Contacts, and Calls. Picking a type shows only that type's fields, hint, and gold button. Switching type clears every field. Placeholders never travel as values. Only Apple iCloud starts with `https://caldav.icloud.com`. Color dots appear only on ICS connect. After a successful connect the **Hub** returns to that **Account** card. Reauth keeps the identity fixed and labels the secret with the same **Provider** name as connect. Other **Settings** areas stay as they are.

## User Stories

1. As a user, I want **Settings → Accounts** to keep the current master-detail studio, so that the **Account** list, detail card, and catalog stay where I already look.
2. As a user, I want the **Account** list to stay grouped by **Work** and **Personal**, so that this change does not invent a second list order.
3. As a user, I want Devices, Notifications, Startup, Sync, News feeds, Hub, **Babelfish**, Transcription, and **HubBackup** to keep today's pages, so that login cleanup does not move Hub-wide preferences.
4. As a user, I want the connect catalog to keep all 14 **Provider**s, so that no service disappears while the forms are cleaned up.
5. As a user, I want those 14 **Provider**s grouped as Chat, Calendar, Mail, Contacts, and Calls, so that I pick a family before a tile.
6. As a user, I want Chat to list Slack, Matrix, Nextcloud Talk, Teams Org, Teams Personal, and the IPC plugin, so that chat **Account**s sit together.
7. As a user, I want Calendar to list Apple iCloud, Google, Nextcloud, Custom CalDAV, and ICS, so that calendar **Account**s sit together.
8. As a user, I want Mail to list IMAP, Contacts to list CardDAV, and Calls to list SIP / VoIP, so that those **Account**s are not mixed into Chat.
9. As a user, I want picking a **Provider** to show only that **Provider**'s fields, so that a Slack connect never shows a CalDAV address.
10. As a user, I want switching **Provider** to clear every connect field, so that a value from the previous type cannot be submitted.
11. As a user, I want a placeholder to stay a placeholder, so that `https://matrix.example.com` is never sent as a homeserver.
12. As a user, I want every connect form except Apple iCloud to start with empty fields, so that `imap.example.com` and similar samples are not real values.
13. As a user, I want Apple iCloud to start with `https://caldav.icloud.com`, so that the known Apple endpoint is already filled.
14. As a user, I want Teams Org connect to start in **Work** and Teams Personal connect to start in **Personal**, so that those two **Account**s keep today's **Context** default.
15. As a user, I want every other **Provider** to keep the last chosen **Context**, still changeable before connect, so that Work and Personal stay a choice and not a leftover field.
16. As a user, I want color dots only on ICS connect, so that a color I pick is the color ICS stores.
17. As a user, I want iCloud, Google, Nextcloud, CalDAV, and Teams to keep color on the **Account** card after connect, so that discovered calendars are not painted from unused dots.
18. As a user, I want Slack, Matrix, Talk, SIP, IMAP, CardDAV, and the plugin to show no color dots on connect, so that a chat or mail login is not dressed as a calendar.
19. As a user, I want Teams Org connect to ask only for an optional **Hub** name and then open Teams sign-in, so that Teams stays a browser **Session**.
20. As a user, I want Teams Personal connect to ask only for an optional **Hub** name and then open Teams sign-in, so that Personal Teams matches Org.
21. As a user, I want Google connect to ask for **Hub** name, OAuth client id, and optional client secret, then start Google browser sign-in, so that Google keeps the credentials it already needs.
22. As a user, I want Apple iCloud connect to ask for **Hub** name, CalDAV address, Apple ID, and app-specific password, so that iCloud is not asked for a Slack token.
23. As a user, I want Nextcloud calendar connect to ask for **Hub** name, Nextcloud address, username, and app password, so that the Hub can add `/remote.php/dav`.
24. As a user, I want Custom CalDAV connect to ask for **Hub** name, CalDAV address, username, and password, so that a generic calendar stays a calendar form.
25. As a user, I want ICS connect to ask for **Hub** name, ICS address, and color, so that a read-only feed needs no secret.
26. As a user, I want Slack connect to ask only for an optional **Hub** name and a Slack user OAuth token, so that team id and user id still come from Slack.
27. As a user, I want Slack connect to show no URL field and no typed `oauth`, so that a leftover address cannot start OAuth.
28. As a user, I want the Slack browser sign-in control hidden unless a Slack client id and client secret are already available, so that Connect does not demand credentials the form does not collect.
29. As a user, I want Slack connect to keep refusing `xapp-`, `xoxb-`, and any `xoxe.` token, so that only a classic `xoxp-` user token becomes a **Session**.
30. As a user, I want Matrix connect to ask for optional **Hub** name, homeserver, MXID, access token, and optional device id, so that the first field is no longer the device id.
31. As a user, I want an empty Matrix device id to keep `XBABEL`, so that a blank optional field still creates a named device.
32. As a user, I want a Matrix **Account** to use my optional **Hub** name when I typed one, so that the list is not forced to `Matrix · {MXID}`.
33. As a user, I want Nextcloud Talk connect to ask for optional **Hub** name, Talk address, username, and app password, so that Talk is not asked for the account password.
34. As a user, I want SIP connect to ask for optional **Hub** name, registrar, username, and SIP password, so that telephony has its own form.
35. As a user, I want IMAP connect to ask for **Hub** name, IMAP host, username, and password or app password, so that mail is not asked to discover calendars.
36. As a user, I want CardDAV connect to ask for **Hub** name, CardDAV address, username, and password or app password, so that contacts have their own form.
37. As a user, I want IPC plugin connect to ask for **Hub** name, command path, and optional arguments, so that a plugin never shows a secret field.
38. As a user, I want Teams Org and Teams Personal to use the gold button «Teams-Anmeldung öffnen» / «Open Teams sign-in», so that the action matches the browser **Session**.
39. As a user, I want Google to use «Google-Anmeldung starten» / «Start Google sign-in», so that Google is not labelled as calendar discovery alone.
40. As a user, I want Apple iCloud, Nextcloud, and Custom CalDAV to use «Kalender laden» / «Load calendars», so that those three still discover calendars.
41. As a user, I want ICS to use «ICS hinzufügen» / «Add ICS», so that a feed is added rather than signed in.
42. As a user, I want Slack, Matrix, Talk, SIP, IMAP, CardDAV, and the plugin to use «Verbinden» / «Connect», so that chat, mail, contacts, and calls are not told to discover calendars.
43. As a user, I want each **Provider** to show its own hint in the active **InterfaceLanguage**, so that the sentence names the values that form needs.
44. As a user, I want the Slack hint to say the token comes from the Slack app under OAuth & Permissions, starts with `xoxp-`, token rotation stays off, and `xoxe.` is refused, so that a rotated token is explained before Connect.
45. As a user, I want the Slack hint to keep listing the required user scopes, so that a missing mark-read scope is still visible.
46. As a user, I want the Apple hint to name the app-specific password from account.apple.com, so that I do not paste the Apple ID password.
47. As a user, I want the Talk hint to name the Nextcloud app password, so that I do not paste the Nextcloud login password.
48. As a user, I want the Google hint to name the OAuth client id, so that Google stays distinct from Slack paste.
49. As a user, I want a missing required value to name that field, such as «Slack user OAuth token is missing» or «Apple ID is missing», so that one generic «URL is missing» cannot cover every **Provider**.
50. As a user, I want a connect or reauth failure to appear as one sentence in the active **InterfaceLanguage** under the form, so that I see what to do next.
51. As a user, I want that sentence to omit an `Error:` prefix and raw Slack, Google, CalDAV, IMAP, or SIP payloads, so that **Settings** stays readable.
52. As a user, I want a successful connect of any of the 14 **Provider**s to return to that **Account** card, so that a leftover form does not look like a second attempt.
53. As a user, I want Google and CalDAV to return to the card only after browser sign-in or discovery succeeds, so that a cancelled browser does not pretend the **Account** exists.
54. As a user, I want secrets to stay in the OS keyring, so that `config.toml` never holds a password, token, or client secret.
55. As a user, I want «Erneut anmelden» to stay absent on Teams, ICS, and the plugin, so that those **Account**s keep today's lifecycle.
56. As a user, I want Google «Erneut anmelden» to stay the browser sign-in with the stored client, so that Google does not grow a paste field.
57. As a user, I want Apple reauth to label the secret «App-spezifisches Passwort» / «App-specific password», so that the replacement matches iCloud connect.
58. As a user, I want Nextcloud calendar and Talk reauth to label the secret «App-Passwort» / «App password», so that I replace the app password and not the login password.
59. As a user, I want Custom CalDAV, IMAP, CardDAV, and SIP reauth to label the secret «Passwort» / «Password», or the SIP password label, so that the box is no longer nameless.
60. As a user, I want Matrix reauth to label the secret «Matrix-Zugriffstoken» / «Matrix access token», so that the replacement is clearly the Matrix secret.
61. As a user, I want Slack reauth to label the secret «Slack User OAuth Token», so that I paste the same kind of token as connect.
62. As a user, I want reauth to keep the current identity as fixed text, so that replacing a secret does not edit the Apple ID, MXID, host, or Slack team.
63. As a user, I want Slack reauth to keep the same token-type rule as connect, so that a rotated or bot token cannot replace a classic user token.
64. As a user, I want **Settings** search to find the new field labels and hints in German and English, so that «User OAuth Token» opens the Slack form.
65. As a user, I want every new visible label, hint, button, placeholder, and error to live in the bilingual catalog with Swiss German spelling, so that one **InterfaceLanguage** covers the cleaned forms.
66. As a user, I want automated tests to drive the **Hub** catalog and the Settings shell seams, so that CI needs no live Slack, Google, or CalDAV server.
67. As the owner, I want to connect each **Provider** I actually use from its own form, so that the live **Settings** page matches this spec.

## Implementation Decisions

- Stay on the existing Settings studio, **Account** lifecycle, and per-**Provider** `add_*` paths. No new crate. No config schema change.
- The **Hub** catalog is the source of the connect form: group, field list, labels, placeholders, hint, gold button, **Context** default, ICS color visibility, and missing-field sentences. The shell draws that catalog and does not keep a second field map.
- Catalog groups: Chat (Slack, Matrix, Nextcloud Talk, Teams Org, Teams Personal, IPC plugin), Calendar (Apple iCloud, Google, Nextcloud, Custom CalDAV, ICS), Mail (IMAP), Contacts (CardDAV), Calls (SIP / VoIP). The 14 types and their order inside a group stay the current catalog order filtered by group.
- Field catalog is the table agreed in grilling: Teams name only; Google name, client id, optional secret; Apple name, CalDAV address, Apple ID, app-specific password; Nextcloud and CalDAV name, address, username, password or app password; ICS name, address, color; Slack optional name and user OAuth token; Matrix optional name, homeserver, MXID, access token, optional device id; Talk optional name, address, username, app password; SIP optional name, registrar, username, password; IMAP and CardDAV name, address or host, username, password or app password; plugin name, command path, optional arguments.
- Switching **Provider** clears every connect field, then applies only Apple iCloud's real default URL. Placeholders are display-only.
- Slack paste stays the connect path. The URL/`oauth` field is removed. Browser Slack OAuth remains available only when client id and client secret are already present; this spec does not add Slack client fields. Classic `xoxp-` only; `xoxe.` stays refused (ADR-0011 paste fallback; rotation remains out).
- Matrix takes an access token from a Matrix client, not the account password: password login is not implemented.
- Matrix connect gains an optional **Hub** name. Device id is its own optional field; empty means `XBABEL`. The **Account** label is the typed name, otherwise the existing `Matrix · {MXID}` fallback.
- ICS is the only connect form that stores a chosen color. Other **CalendarSource** colors stay on the **Account** card.
- Connect commit labels are per **Provider** as in the user stories. At most one filled gold button on the front surface.
- Reauth keeps lifecycle rules: Teams use «Anmeldefenster öffnen»; ICS and plugin omit reauth; Google stays browser sign-in; every other secret **Account** shows identity plus one labelled secret field.
- Missing-field and failure copy comes from the catalog in the active **InterfaceLanguage**. German uses Swiss spelling and «…».
- Successful connect returns to the new **Account** card for all 14 **Provider**s, after async Google or CalDAV work succeeds.
- Secrets stay in `SecretStore`. Network connect work stays off the **Hub** UI tick and click callbacks, same as today.
- No glossary change. No new ADR. Settings studio master-detail and ADR-0016 backup stay untouched.

## Testing Decisions

A good test observes external behaviour at a named seam: which fields, labels, hints, buttons, groups, placeholders, and sentences the **Hub** exposes, and whether the shell draws and submits only those. It does not assert GPUI pixels or HTTP client internals.

1. **Hub seam (primary):** `HubController` catalog and reauth form. Covers the 14 field lists, groups, commit labels, hints, **Context** defaults, ICS-only color, placeholder vs Apple default URL, missing-field sentences, search hits for new labels, reauth labels, Slack token-type refusal on connect and reauth, Matrix **Hub** name and default device id. Prior art: `settings_onboarding_form`, Slack Settings catalog tests, reauth form tests.
2. **Settings shell seam:** visible controls. Covers that the shell draws the catalog fields, clears them on **Provider** switch, does not submit placeholders, shows the failure sentence under the form, and returns to the **Account** card after success. A controller-only test does not close a visible-control story. Prior art: Settings shell tests that assert the studio cards call the catalog.

CI stays on fakes and local stores. Live connect of each **Provider** is the owner check, not a CI gate.

## Out of Scope

- Slack token rotation, refresh tokens, and `xoxe.xoxp-` **Session**s.
- Adding Slack client id and client secret fields to the connect form.
- Changing **Account** list grouping, rename, **Context** switch, remove, or source management.
- Devices, Notifications, Startup, Sync, News feeds, Hub, **Babelfish**, Transcription, **HubBackup**, Jitsi base URL.
- Public Slack channels, Socket Mode, Slack files, reactions, Huddles.
- New **Provider**s, OAuth for Matrix or Talk, SIP TLS.
- Restyling the Settings chrome beyond grouping, fields, copy, and the return to the **Account** card.
- The slack-readable-inbox owner live check.

## Further Notes

- Glossary: **Account**, **Hub**, **Provider**, **Session**, **Context**, **Settings**, **InterfaceLanguage**, **CalendarSource**, **MailSource**, **AddressBookSource**, **SecretStore**, **HubBackup**.
- Live defect that motivated this spec: Slack connect showed mixed leftover fields (`oauth`, `https://caldav.icloud.com`) and a rotated `xoxe.xoxp-` token; the same shared form serves all 14 **Provider**s.
- Owner check after the tickets: connect or reauth from each form the owner uses, with no leftover field from another **Provider**.
