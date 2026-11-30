# 07: Dual Teams Session Manager & Outlook/Teams Calendar

**What to build:** Productize Spike B in `xbabel-teams` to manage concurrent Microsoft Teams Org (`teams.cloud.microsoft`) and Personal (`teams.live.com/v2/`) **`Session`**s with MSAL hydration readiness checks, `msal.cache.encryption` cookie persistence, and zero tokens on plain disk; wire Outlook/Teams calendar Read/Write/RSVP and Teams meeting-link creation into the unified calendar.

**Blocked by:** 01, 03, 04

**Status:** ready-for-agent

- [ ] Accounts dialog supports connecting both Teams Org and Teams Personal **Account**s concurrently (Visible sign-in flow → Headless runtime) with zero tokens persisted to plain disk.
- [ ] Readiness checks wait for MSAL hydration (`msal` localStorage keys + `msal.cache.encryption` cookie) and read CDP `/json/list` strictly by `Content-Length`.
- [ ] Outlook/Teams `calendarView` events sync into **`UnifiedEvent`**s, merge with Google/CalDAV via iCal UID and Teams join URL, and support Write/RSVP plus Teams online-meeting link creation.
- [ ] Clicking Join on a Teams event during Feature #1 routes to **`MeetingStage`** in the matching Teams **`Account`** profile, while session tests verify readiness and zero-disk invariants against loopback CDP servers.
