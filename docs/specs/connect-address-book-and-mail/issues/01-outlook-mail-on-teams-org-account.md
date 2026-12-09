# 01: Connect Outlook mail on a Teams Org Account

**What to build:** The card of a Teams Org **Account** in **Settings** offers «Mail verbinden» / "Connect mail". A click creates a Graph **MailSource** on that **Account** without any consent screen, because the Teams Graph token the **Hub** already stores for that **Account** reads mail. The new source is switched on, takes the **Context** of its **Account**, is named «Outlook-Mail» / "Outlook mail", and fetches once right away through the existing background sync, so its **MailMessage**s reach the person sheet. Without a valid Teams Graph token the source reports «Teams-Sitzung nötig» / "Teams session needed", as calendars do. Once the **Account** has a Graph **MailSource**, the control is gone.

This ticket introduces the Hub controller's connect shape that tickets 02 and 03 reuse: per **Account**, which source kinds can be connected; for one chosen kind, «create now» or «consent needed for this permission set». A Teams Org **Account** only ever answers «create now». A Google **Account** and a Graph **AddressBookSource** are not offered yet.

It also corrects `docs/FEATURES.md`: the «Sektion Personen» line stops claiming Microsoft Graph and Google People address books sync. The «Person-zentrierte Mail-Historie» line stops claiming Gmail and Graph mail until 01 and 03 land. Microsoft contacts stays the open item already listed.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/controller/source_connect.rs` (new), `crates/xbabel-app/src/controller/mod.rs`, `crates/xbabel-app/src/controller/interface_language/copy_hub_2.rs`, `crates/xbabel-app/src/ui_settings/source_connect.rs` (new), `crates/xbabel-app/src/ui_settings/accounts.rs`, `crates/xbabel-app/src/main.rs`, `docs/FEATURES.md`

**Status:** ready-for-agent

- [ ] The **Hub** offers connecting a Graph **MailSource** for a Teams Org **Account** that has none, and offers nothing for one that already has it. A Teams Personal **Account** is offered nothing.
- [ ] Connecting creates the Graph **MailSource** on that **Account**: switched on, the **Account**'s **Context**, named «Outlook-Mail» in `Deutsch CH` and "Outlook mail" in `English`, and the **Account**'s existing Graph secret key. No consent is asked and no secret is written.
- [ ] Connecting asks the **Hub**'s background sync to fetch that one source right away; with a fake mail provider its **MailMessage**s reach the person sheet of a matching **Person** without waiting for the next sync tick.
- [ ] Without a stored Teams Graph token for that **Account**, the source shows «Teams-Sitzung nötig» / "Teams session needed" in **Settings**, not a raw provider error.
- [ ] The «Mail verbinden» control on the Teams Org **Account** card in `ui_settings` calls the controller, and `main.rs` hands the connect request to it. The test stays red until both files call the controller method.
- [ ] `docs/FEATURES.md` no longer lists Microsoft Graph or Google People address books, or Gmail and Graph mail, as synced in the live **Hub**.
- [ ] Headless test on `HubController` for each **Hub** checkbox above.
