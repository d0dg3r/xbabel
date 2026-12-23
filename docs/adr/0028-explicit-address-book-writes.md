# Explicit Address Book Writes

The former ADR-0007 kept every **AddressBookSource** read-only and left write-back for a later decision. The **Personen** section needs to create, change, and remove one entry on a chosen source, and to copy a **Person** onto sources the user selects. Those writes are explicit. Saving a **DirectoryPerson**, searching, opening a 1:1 **Conversation**, or placing a **Call** does not write to a source. There is no background reconcile.

## Considered Options

- **Stay read-only:** rejected. The user cannot correct a name, an email, or a phone on Graph, Google People, or CardDAV from the **Hub**.
- **Push every edit of the merged Person to every source:** rejected. One edit would fan out to books the user did not name, and a failure on one source would tangle the others.
- **Continuous two-way sync:** rejected. Conflicts would write while the user is doing something else.

## Consequences

- `AddressBookProvider` grows beyond listing entries. A write names one **AddressBookSource** and carries the display name, emails, and phones. Reconcile is one such write per selected source.
- The merged **Person** is what a selected source receives. A source the user did not select stays as it is. A failed source leaves the local **Person** in place, names that source, and does not roll back sources that already succeeded.
- The merge key stays a normalized email. A **DirectoryPerson** save still does not create a source entry by itself.
- Mail stays read-only. Street addresses, photos, birthdays, notes, and distribution lists are not part of this write.
- Secrets stay in the OS keyring. The feature spec is `docs/specs/people/spec.md`.
