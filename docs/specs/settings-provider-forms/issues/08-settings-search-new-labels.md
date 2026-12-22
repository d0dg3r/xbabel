# 08: Settings search for new labels

**What to build:** **Settings** search finds the new connect and reauth field labels and hints in German and English, and opens the matching **Accounts** form.

**Blocked by:** 02 Slack connect form; 03 Matrix connect form; 04 Talk, Teams, and plugin connect forms; 05 Calendar connect forms; 06 IMAP, CardDAV, and SIP connect forms; 07 Reauth field labels

**Touches:** `crates/xbabel-app/src/controller/settings_areas.rs`, `crates/xbabel-app/src/controller/connect_copy.rs`

**Status:** ready-for-agent

- [ ] **Hub**: `settings_search_hits` for «User OAuth Token» / the German Slack token label returns a hit that opens **Settings → Accounts** on the Slack connect form.
- [ ] **Hub**: search finds the Matrix device-id label, the Apple app-specific password label, the ICS color label, and the SIP registrar label in German and English.
- [ ] **Hub**: search finds the Slack hint sentence about `xoxp-` and the Apple hint about the app-specific password.
- [ ] **Hub**: an empty query still leaves the selected **Settings** area on the right. Search does not invent hits for Devices or **HubBackup** from these new **Account** labels.
- [ ] Headless test at the seam each checkbox names.
