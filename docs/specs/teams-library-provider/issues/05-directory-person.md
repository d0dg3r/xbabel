# 05: DirectoryPerson

**What to build:** Die Suche auf Org und Personal liefert **DirectoryPerson**. Öffnen startet eine **Conversation**. Gleiche E-Mail zeigt die verknüpfte **Person**, wird aber kein Adressbuch-Eintrag. Ein Suchfehler lässt die Listen stehen.

**Blocked by:** 03, 04

**Status:** ready-for-agent

- [ ] Org- und Personal-Suche liefern **DirectoryPerson**-Treffer.
- [ ] Öffnen eines Treffers startet eine **Conversation** mit einem **Participant**.
- [ ] Eine passende E-Mail zeigt die verknüpfte **Person**, legt aber keinen **AddressBookSource**-Eintrag an.
- [ ] Ein Suchfehler lässt die bestehenden Listen stehen und erscheint im **Hub**.
- [ ] Headless-Tests decken Treffer, Verknüpfung und Fehler ab.
