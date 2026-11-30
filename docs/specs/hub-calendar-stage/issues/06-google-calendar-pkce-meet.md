# 06: Google Calendar (OAuth PKCE, Read/Write Sync & Meet Link Generator)

**What to build:** Connect Google Calendar via OAuth 2.0 Desktop PKCE (refresh tokens stored in `SecretStore`, client ID/secret via Settings or `XBABEL_GOOGLE_CLIENT_ID` / `XBABEL_GOOGLE_CLIENT_SECRET`), sync multiple Google **`CalendarSource`**s with Read/Write/RSVP support, merge duplicates cleanly with other sources, and enable Google Meet link generation (`conferenceData`) in the event editor.

**Blocked by:** 01, 03

**Status:** ready-for-agent

- [ ] Accounts dialog launches Google OAuth Desktop PKCE on an ephemeral `127.0.0.1` callback port and stores refresh tokens strictly in `SecretStore`.
- [ ] Discovered Google calendars appear as toggleable, color-coded **`CalendarSource`**s synced into **`UnifiedEvent`**s and deduplicated via iCal UID / join URL.
- [ ] Creating, editing, and RSVPing to Google events writes to Google Calendar API v3 and supports generating Google Meet links via `conferenceData`.
- [ ] Connector tests verify OAuth PKCE state validation, Google event mapping (timed UTC vs all-day `NaiveDate`), and conference link creation against a local test HTTP server.
