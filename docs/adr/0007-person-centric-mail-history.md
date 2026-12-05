# Person-Centric Mail History (Carve-Out from Anti-Scope)

ADR-0001 excludes email *clients*. Feature #3 still allows a narrow carve-out: the **Hub** syncs **MailMessage**s from **MailSource**s and shows them on a **Person** (opened from a **Conversation**, **Call**, or **MeetingStage** **Participant**), so meeting talk about «that email» lands on the right history. A full inbox, folder tree, and compose-first mail UI remain out of scope.

## Considered Options

- **Keep a hard ban on all mail**: rejected because chat and meetings routinely refer to prior email, and without person-linked history the **Hub** forces a context switch to an external client at the worst moment.
- **Ship a full mail client in the Hub**: rejected; it recreates the ADR-0001 dilution problem and competes with Outlook/Gmail instead of serving scheduling and conversation context.

## Consequences

- **AddressBookSource** sync and **Person** merge exist so chat/meeting identity can map onto email addresses.
- **Person** merge key is a shared normalized email address only; display-name-only matches never auto-merge.
- A **MailMessage** links to a **Person** when From, To, or Cc contains one of that **Person**'s emails (Bcc out of scope for v1).
- Work and Personal **MailSource**s may both contribute to one **Person**; each **MailMessage** keeps a **Context** badge and respects the Hub **Context** filter.
- v1 mail sync is read-only into the local cache and sending mail needs a later ADR; explicit address-book writes are ADR-0028.
- v1 UI is a person sheet/pane (from 1:1 **Conversation**, **Call**, or **MeetingStage** **Participant**), not a Mail rail. A **Participant** without a resolvable email shows an honest empty state, not a fake history.
- The person sheet lists **MailMessage**s in a flat chronological list (subject, date, snippet, **Context** badge); threading is later. Default cache window is 24 months of metadata/snippet per **MailSource**; bodies load on open; no full-mailbox mirror.
- **AddressBookSource** / **MailSource** attach to existing Google and Teams/Graph **Account**s (extra OAuth scopes), not a separate account kind. CardDAV follows the CalDAV pattern later.
- v1 has no mail desktop notifications; the Hub **Context** filter still applies to the sheet.
- Opened **MailMessage**s show attachment metadata only in v1 (name, size, type); download/open comes later.
- The Hub never marks messages read on the server in v1; any «opened» affordance is local UI state only.
- A **Participant** without email can receive one manual local email assignment onto the **Person** (not written back to the address book).
- An explicit local save of a **DirectoryPerson** stores that hit's name and email on a **Person**. The hit stays a **DirectoryPerson** and is not written to an **AddressBookSource**. Explicit writes onto a chosen source are ADR-0028. Mail stays read-only.
- Feature specs live under `docs/specs/person-mail/`.
- Any later move toward compose or folder browsing needs a new ADR; this carve-out alone does not authorize it.
