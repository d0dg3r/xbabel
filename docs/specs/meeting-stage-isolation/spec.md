# Feature Spec: MeetingStage Isolation

**Status:** done

Wave 3 of the [audit 2026-12-13](../../audit/2026-12-13-fehler-luecken-plan.md), finding B2.

## Problem Statement

A Jitsi, Google Meet or Zoom link on a Teams **Account**'s event opens the **MeetingStage** in that **Account**'s partition: the same Chromium profile as the signed-in Teams **Session**, with its cookies and MSAL cache. A foreign meeting page can then run next to the Teams login. A Nextcloud Talk link from any host opens in the configured Talk **Account**'s partition. `show_borrowed_session` navigates the running Teams page to whatever the link says, without checking that it is a Teams host. Plain `http://` links are opened too.

## Solution

A partition belongs to one site. Only a Teams meeting link on a Teams host uses the **Account**'s partition. Every other link gets its own partition named after its platform and host. A Talk link uses the Talk **Account**'s partition only when it is on that **Account**'s host. The **MeetingStage** opens only `https://` links, and borrows the running Teams page only for a Teams meeting link on a Teams host.

## Tickets

- [01: A partition per platform and host](issues/01-partition-per-site.md) (`done`)
- [02: The MeetingStage opens only https and borrows Teams only for Teams](issues/02-stage-guards.md) (`done`)

## User Stories

1. As a **Hub** user, I want a foreign meeting page never to run in my signed-in Teams profile.
2. As a **Hub** user, I want a Talk link from another server not to use my Nextcloud login.
3. As a **Hub** user, I want meeting links to open only over https.
4. As a **Hub** user, I want my running Teams page never to be sent to another site.

## Implementation Decisions

- **Partition by site** (`xbabel-core` `meeting_stage_partition`):
  - A Teams link whose URL `detect_meeting_platform` confirms as Teams keeps `stage_partition_name(account, context)`.
  - Jitsi, Google Meet and Zoom get `jitsi-<host>`, `meet-<host>`, `zoom-<host>`.
  - BigBlueButton keeps `bbb-<host>`.
  - A Talk link gets the configured Talk **Account**'s partition only when its host equals the configured base URL's host; otherwise it gets `talk-<host>` of its own URL.
  - Any other link, including a link that claims Teams on a foreign host, gets `web-<host>`.
  - The sanitized host only uses `[a-z0-9-]`, and no site prefix is `teams`, so a site partition never equals a Teams **Session** partition.
- **https only** (`xbabel-stage` `ChromiumStage`): `open_stage_in_context` and `show_borrowed_session` refuse a link that is not `https://` before any profile lock or spawn. The message is fixed and has catalog copy.
- **Borrow only Teams** (`xbabel-stage` `show_borrowed_session`): it refuses unless `detect_meeting_platform` on the URL says Teams. The **Hub** already borrows only for Teams meetings; the stage no longer trusts that.
- Detection stays a heuristic for labels. Because the partition follows the host, a mislabelled link cannot reach another site's profile.

## Testing Decisions

- `meeting_stage_partition`: table tests for each platform, the Talk host check, a Teams label on a foreign host and an `http` link.
- `ChromiumStage` with a fake spawner: an http link and a non-Teams borrow fail with the fixed message and spawn nothing.
- Catalog: the English copy for both new messages.

## Out of Scope

- Moving existing profile folders: old Jitsi/Meet/Zoom visits in the **Account** partition stay where they are. The owner can clear them in **Settings**.
- The other wave 3 findings.
