# 02: Settings sub-nav & grouped Account list

**What to build:** Inside **Settings**, the left sub-navigation keeps the four areas (**Account**s, Hub, **Babelfish**, **HubBackup**) with search, subtitles, and count badges. The **Account**s area shows a Master list grouped under **Work** and **Personal**, filtered by the active **Context** and the **Settings** search query. Every row carries a **Provider** badge, title, exact **Provider**/auth kind, identity, live status, and capability pills — including standalone CalDAV/iCloud, ICS, IMAP, and CardDAV setups that today only appear as orphaned sources.

**Blocked by:** 01: App frame, clean rail & full stage

**Status:** ready-for-agent

- [ ] **Hub** exposes a unified **Settings** **Account** summary list grouped by **Context**, synthesised from configured **Account**s and standalone **CalendarSource**, **MailSource**, **AddressBookSource**, chat, and SIP entries so no configured source is orphaned.
- [ ] Each **Settings** **Account** summary carries **Provider** badge, display title, localised **Provider**/auth kind, identity, live status with localised text, and capability tags.
- [ ] The list respects the active **Context** filter and the **Settings** search query.
- [ ] The shell renders the four-area sub-navigation with search/subtitles/counts and the grouped Master list beside it.
