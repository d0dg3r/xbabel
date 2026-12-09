# 03: Connect Gmail with an extra permission

**What to build:** The card of a Google **Account** in **Settings** also offers «Mail verbinden» / "Connect mail". It runs the same extra-permission path as ticket 02, for the Gmail read-only permission. After a successful consent, or at once when the grant already covers it, the Gmail **MailSource** is created: switched on, the **Account**'s **Context**, named «Gmail», fetching once right away, so its **MailMessage**s reach the person sheet. The grant keeps every permission granted before, so connecting Gmail does not break the calendar or the Google contacts.

**Blocked by:** 02

**Touches:** `crates/xbabel-app/src/controller/source_connect.rs`, `crates/xbabel-app/src/controller/interface_language/copy_google.rs`, `crates/xbabel-app/src/ui_settings/source_connect.rs`

**Status:** ready-for-agent

- [ ] The **Hub** answers «consent needed» with exactly the Gmail read-only permission for a Google **Account** whose grant does not cover it, and «create now» for one whose grant does.
- [ ] Handing the **Hub** a successful consent stores the grant and creates the Gmail **MailSource**: switched on, the **Account**'s **Context**, named «Gmail», and fetched once right away so its **MailMessage**s reach the person sheet of a matching **Person**.
- [ ] After connecting Gmail, the grant's permission record still holds the calendar and, where granted, the contacts permission.
- [ ] Once the **Account** has a Gmail **MailSource**, connecting it is no longer offered. Removing it keeps the grant; connecting again answers «create now».
- [ ] The «Mail verbinden» control on the Google **Account** card in `ui_settings` calls the controller. The test stays red until that file calls the controller method.
- [ ] Headless test on `HubController` for each **Hub** checkbox above.
