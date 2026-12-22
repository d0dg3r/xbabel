# 01: Catalog-driven connect form

**What to build:** Connecting an **Account** in **Settings** draws its fields from the **Hub** catalog. The 14 **Provider**s stay, grouped as Chat, Calendar, Mail, Contacts, and Calls. Switching **Provider** clears every connect field. Placeholders stay placeholders. Today's connect still works for every type.

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/controller/settings_catalog.rs`, `crates/xbabel-app/src/controller/connect_copy.rs`, `crates/xbabel-app/src/ui_settings/studio_cards.rs`, `crates/xbabel-app/src/ui_settings/onboarding.rs`

**Status:** ready-for-agent

- [ ] **Hub**: `settings_onboarding_catalog` still lists all 14 **Provider**s. Each entry carries a group: Chat (Slack, Matrix, Nextcloud Talk, Teams Org, Teams Personal, IPC plugin), Calendar (Apple iCloud, Google, Nextcloud, Custom CalDAV, ICS), Mail (IMAP), Contacts (CardDAV), Calls (SIP / VoIP). Order inside a group stays the current catalog order filtered by that group.
- [ ] **Hub**: `settings_onboarding_form` for the selected **Provider** returns a named field list, not only the four flags name/url/username/secret. Each field has a label, optional placeholder, and whether it is secret.
- [ ] **Hub**: switching the selected **Provider** clears every connect field value. Apple iCloud is the only type whose CalDAV address may start as `https://caldav.icloud.com`. A Matrix placeholder such as `https://matrix.example.com` is not a stored field value.
- [ ] **Hub**: submitting a form whose visible value equals only a placeholder treats that field as empty.
- [ ] **Settings** shell: the connect form paints the catalog field list for the selected **Provider**. The test drives the shell path that draws those fields, not only the catalog helper.
- [ ] **Settings** shell: the catalog paints the five groups and the **Provider** tiles inside the selected group. The **Account** list stays grouped by **Work** and **Personal**. Devices, Notifications, Startup, Sync, News feeds, Hub, **Babelfish**, Transcription, and **HubBackup** keep today's pages.
- [ ] **Settings** shell: choosing another **Provider** tile clears the painted inputs. The test drives the shell select path.
- [ ] Headless test at the seam each checkbox names.
- [ ] If `ui_settings/studio_cards.rs` would pass 1200 lines, the new catalog drawing lives in the named sibling and that file only shrinks or stays.
