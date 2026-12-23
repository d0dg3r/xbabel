# Feature Spec: Connect Google Contacts, Gmail & Outlook Mail

**Status:** done

**Tickets:** [`issues/`](issues/) — `01` Outlook mail; `02` Google contacts (blocked by `01`); `03` Gmail, `04` reauthentication, `05` disabled-API message (each blocked by `02`).

## Problem Statement

The **Personen** section, the person sheet, and the explicit address-book writes of ADR-0028 are built for Google People and Microsoft Graph **AddressBookSource**s, and the mail history of the former ADR-0007 is built for Gmail and Graph **MailSource**s. The live **Hub** never gets any of them. **Settings** can add a CardDAV **AddressBookSource** and an IMAP **MailSource**, nothing else. No path creates a Google People or Graph **AddressBookSource**, or a Gmail or Graph **MailSource**, outside tests.

A Google **Account** signs in for its calendar only. Its grant does not cover contacts or mail, so even a hand-made source would be refused by Google. A Teams Org **Account** carries a Graph token that already reads and writes mail, but no **MailSource** ever uses it.

The user connects Google and Teams, sees calendars, and finds the Google address book, Gmail, and Outlook mail missing. `docs/FEATURES.md` claims Graph and Google People are synced.

## Solution

The card of a Google **Account** in **Settings** offers «Adressbuch verbinden» and «Mail verbinden». The card of a Teams Org **Account** offers «Mail verbinden». A click creates the matching source on that **Account**: Google contacts as an **AddressBookSource**, Gmail or Outlook mail as a **MailSource**.

For Google, the click asks Google once for the one extra permission that source needs, in the browser, on top of what the **Account** already granted. The calendar sign-in stays as it is. If the **Account** already granted that permission, no browser opens. For Outlook mail, the Teams Graph token already reads mail, so no consent is asked. Without a valid token the source says that a Teams **Session** is needed, as calendars do today.

A new source is switched on, takes the **Context** of its **Account**, is named «Google Kontakte», «Gmail», or «Outlook-Mail», and fetches once in the background right away.

When the user's own Google Cloud project has the People API or the Gmail API switched off, the source says so in a sentence that names the API and links the page that switches it on.

Microsoft contacts are not part of this spec. The Teams Graph token has no contacts permission, so they need their own Microsoft sign-in in a later spec.

## User Stories

1. As a user, I want «Adressbuch verbinden» on the card of a Google **Account**, so that my Google contacts reach **Personen**.
2. As a user, I want «Mail verbinden» on the card of a Google **Account**, so that Gmail reaches the person sheet.
3. As a user, I want «Mail verbinden» on the card of a Teams Org **Account**, so that Outlook mail reaches the person sheet.
4. As a user, I want the Google click to ask only for the permission that source needs, so that I do not grant mail access when I wanted contacts.
5. As a user, I want the Google consent to keep the calendar permission I already gave, so that connecting contacts does not break my calendar.
6. As a user, I want my calendar sign-in to stay a calendar-only consent, so that a new **Account** is not asked for contacts and mail up front.
7. As a user, I want no browser to open when my **Account** already granted that permission, so that reconnecting a source is one click.
8. As a user, I want the Google address book permission to allow writes, so that create, change, and delete on that **AddressBookSource** (ADR-0028) work instead of failing.
9. As a user, I want the Gmail permission to stay read-only, so that the **Hub** can never send or delete my mail (the shipped slice; ADR-0040 later widens this).
10. As a user, I want Outlook mail to connect without a consent screen, so that the Teams sign-in I already have is enough.
11. As a user, I want an Outlook **MailSource** without a valid Teams Graph token to say that a Teams **Session** is needed, so that I know why it is empty.
12. As a user, I want the source to appear only after the consent succeeded, so that a cancelled browser leaves no half source behind.
13. As a user, I want a cancelled or failed consent to say so on the **Account** card, so that I can try again.
14. As a user, I want a new source switched on, so that it works without a second click.
15. As a user, I want a new source in the **Context** of its **Account**, so that Work contacts stay Work.
16. As a user, I want the new source named «Google Kontakte», «Gmail», or «Outlook-Mail» under its **Account**, so that I can tell sources of two **Account**s apart.
17. As a user, I want the new source to fetch once right away in the background, so that **Personen** and the person sheet fill without waiting for the next sync.
18. As a user, I want that first fetch to stay off the UI callbacks, so that the **Hub** does not hang while Google or Graph answers.
19. As a user, I want «Adressbuch verbinden» and «Mail verbinden» hidden once that source exists on the **Account**, so that I cannot create the same source twice.
20. As a user, I want a disabled API in my Google Cloud project to show as a sentence that names the People API or the Gmail API, so that I know what to switch on.
21. As a user, I want that sentence to link the page that switches the API on, so that I can fix it in one step.
22. As a user, I want that sentence in my **InterfaceLanguage**, so that `Deutsch CH` and `English` both read naturally.
23. As a user, I want any other Google or Graph error to keep the existing source error copy, so that only the disabled API gets the new sentence.
24. As a user, I want removing a Google **AddressBookSource** or **MailSource** to keep the **Account**'s Google grant, so that reconnecting needs no new consent.
25. As a user, I want removing the whole Google **Account** to revoke and delete its grant as today, so that a gone **Account** leaves nothing behind.
26. As a user, I want «Neu authentifizieren» on a Google **Account** to ask for the calendar and for every permission whose source still exists on that **Account**, so that contacts and Gmail keep working after a new sign-in.
27. As a user, I want «Neu authentifizieren» not to ask for a permission whose source I removed, so that a new sign-in does not grow my grant.
28. As a user, I want the granted permissions remembered with the grant in the keyring, so that the **Hub** knows without asking Google whether a click needs consent.
29. As a user, I want a grant stored before this feature, which records no permissions, treated as calendar-only, so that the first click asks Google once instead of failing.
30. As a user, I want tokens and grants to stay in the OS keyring, never on plain disk (ADR-0004, ADR-0018), so that connecting mail does not weaken secret handling.
31. As a user, I want **HubBackup** to carry the granted permissions with the grant, so that a restored **Account** still knows what it may do.
32. As a user, I want the setup documentation to list the Google Cloud steps (People API, Gmail API, the two permissions on the consent screen), so that I can prepare my own project.
33. As a user, I want `docs/FEATURES.md` to say which address books and mailboxes really connect, and to list Microsoft contacts as open, so that the inventory is honest.

## Implementation Decisions

- **Google permissions.** Three Google permissions exist: the calendar permission the **Account** uses today, the read-write contacts permission for a Google People **AddressBookSource**, and the read-only Gmail permission for a Gmail **MailSource**. The **AddressBookSource** kind and **MailSource** kind determine which permission a source needs.
- **Incremental consent.** The Google authorization URL takes the set of permissions to request instead of the fixed calendar permission. It asks Google to include already granted permissions. Onboarding still requests only the calendar.
- **Granted permissions on the grant.** The stored Google grant records the permissions Google reported at the code exchange. A grant without that record counts as calendar-only. The record travels with the grant through **HubBackup**. It is never written to plain files.
- **Connect on the Hub controller.** The controller offers, per **Account**, which sources can be connected. For one chosen kind it answers either «create now» or «consent needed for this permission set». After a successful consent the shell hands the new grant to the controller, which stores it and creates the source. Without a successful consent nothing is created. The browser loop stays in the shell, as for the calendar sign-in.
- **New source.** On by default, the **Account**'s **Context**, a fixed name per kind in the **InterfaceLanguage** («Google Kontakte», «Gmail», «Outlook-Mail»), the existing Google or Graph secret key of that **Account**. The controller asks the existing background sync to fetch that one source right away. A kind that already exists on the **Account** is not offered again.
- **Outlook mail.** A Teams Org **Account** can connect a Graph **MailSource** without consent. It uses the Teams Graph token the **Hub** already stores for that **Account**. A missing token is reported on the source as «Teams-Sitzung nötig», the same way as for the calendar.
- **Re-authentication.** «Neu authentifizieren» on a Google **Account** requests the calendar permission plus the permission of every Google **AddressBookSource** and **MailSource** that still exists on that **Account**.
- **Removal.** Removing a Google **AddressBookSource** or **MailSource** keeps the **Account** grant, as `settings-account-sources` already decides for **Account** secrets. Revocation happens only when the **Account** is removed, unchanged.
- **Disabled API.** The People and Gmail adapters recognise Google's «service disabled» refusal and return it as its own error that names the API and carries the activation link Google returns. **Settings** shows it through the copy catalogue in both **InterfaceLanguage**s. Other errors keep their current copy.
- **No new account kind and no Microsoft contacts.** Sources dock onto existing Google and Teams Org **Account**s (ADR-0040). The Teams Graph token has no contacts permission, so a Graph **AddressBookSource** is not offered.
- **Docs.** The first ticket corrects `docs/FEATURES.md`: what connects today, and Microsoft contacts as an open item. The Google setup documentation names the People API, the Gmail API, and the two permissions on the consent screen.

## Testing Decisions

A good test asserts what the **Hub** controller and the provider adapters return, and how configuration and the in-memory secret store change. It does not open a browser, launch Chromium, hit live Google or Graph, or store tokens on disk.

1. **Hub seam (primary).** The headless Hub controller with fakes and the in-memory secret store covers:
   - which sources a Google and a Teams Org **Account** may connect;
   - «create now» versus «consent needed» and the exact permission set asked for;
   - a pre-feature grant counting as calendar-only;
   - no source after a failed or cancelled consent;
   - the new source's kind, name, **Context**, on state, and the immediate background fetch;
   - Outlook mail without consent and «Teams-Sitzung nötig» without a token;
   - no second source of the same kind;
   - the permission set of «Neu authentifizieren» with and without existing Google sources;
   - source removal keeping the grant, **Account** removal still deleting it;
   - the disabled-API sentence and link in both **InterfaceLanguage**s;
   - **HubBackup** carrying the granted permissions.
2. **Provider seam.** Against HTTP doubles:
   - the authorization URL carries the requested permissions and asks to include granted ones;
   - the code exchange returns the granted permissions;
   - People and Gmail map Google's «service disabled» refusal to the disabled-API error with the API name and link, and leave other errors unchanged.
3. **Shell.** The «Adressbuch verbinden» and «Mail verbinden» controls need a checkbox that names `ui_settings` and `main.rs`, red until those files call the controller (see the issue tracker's acceptance seams).

Prior art: the Hub tests for **Settings** **Account** lifecycle and source removal, the Google PKCE tests in `xbabel-calendar`, and the HTTP-double tests for Graph contacts, Google People, and Gmail in `xbabel-mail`.

## Out of Scope

- Microsoft contacts in any form: an own Microsoft sign-in with a contacts permission, Graph `People.Read` as a stand-in, or Outlook web tokens. Later spec.
- Mail or contacts for Teams Personal **Account**s, which have no Graph token.
- Changing what the Google onboarding asks for.
- Revoking a single Google permission when one source is removed.
- A wizard script for the Google Cloud project.
- Sending, deleting, or marking mail on the server (the shipped slice; ADR-0040 later widens this).
- New writes on an **AddressBookSource** beyond ADR-0028.
- CardDAV and IMAP connect flows, which exist.

## Further Notes

- Glossary: **Account**, **Context**, **AddressBookSource**, **MailSource**, **MailMessage**, **Person**, **DirectoryPerson**, **Session**, **Settings**, **HubBackup**, **InterfaceLanguage**.
- ADR-0004 and ADR-0018: secrets stay in the OS keyring, Teams tokens stay off plain disk. ADR-0040: sources dock onto existing **Account**s; the shipped mail slice stays read-only until that client is built. ADR-0028: explicit address-book writes, which is why contacts asks for write access.
- Fact found while grilling (2026-12-09): the Teams Web Client Graph token of an Org **Account** carries `Mail.Read` and `Mail.ReadWrite`, `People.Read`, and `User.ReadBasic.All`, but no `Contacts.*` permission.
- The Google grant uses the user's own Google Cloud client. Gmail's read-only permission is a restricted Google scope. A project in testing mode with the user as a test user works without Google verification.
- Builds on [`person-mail`](../person-mail/spec.md), [`people`](../people/spec.md), and [`settings-account-sources`](../settings-account-sources/spec.md).
