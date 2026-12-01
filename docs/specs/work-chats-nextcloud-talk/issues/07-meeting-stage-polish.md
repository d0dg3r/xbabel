# 07: MeetingStage polish for Talk / BBB

**What to build:** Slim Stage polish — stable Chromium partition per Talk base URL (and existing BBB Smart-Join path), mute/leave reuse, honest Hub error when Stage dies. No Stage UI redesign.

**Blocked by:** 01 — Talk Account exists for partition key (BBB may use event URL host)

**Status:** done

- [x] Partition name derived from Talk base URL (and BBB join host) without writing tokens to disk.
- [x] Mute/Leave continue to work on Talk/BBB Stage sessions.
- [x] Stage spawn/CDP failure surfaces a Hub error string (not silent blank).
