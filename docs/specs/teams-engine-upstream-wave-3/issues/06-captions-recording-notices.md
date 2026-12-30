# 06: Captions, recording and notices in a call

**Status:** ready-for-agent

**Blocked by:** 02

**Touches:** vendor/teams-engine/crates/calling/src/captions.rs, vendor/teams-engine/crates/calling/src/notices.rs

## What to build

Captions update in place, a recording knows the spoken language, notices say who did something. The visible notices are ticket 10.

## Commits

- `d9f35c0e` fix(calls): update live captions in place when recognition results change ID (#1589)
- `acf251db` feat(calls): let users hide their name in live captions and transcripts (#1705)
- `a8b3a180` fix(calls): offer recording while transcription is running (#1934)
- `ca28b6fe` fix(calls): a recording asks for the spoken language, so the transcript is no longer English
- `6fce8355` feat(calls): a transcript in the wrong language offers the one that is heard
- `908326fa` feat(calls): say when somebody in the meeting muted you
- `342447f6` feat(calls): say who started a recording or a transcript and what it means
- `47944db3` fix(calls): reactions use your skin tone, and the newer ones of Teams show as pictures

## Acceptance criteria

- [ ] Every commit above is taken, adapted or skipped with a reason in the ledger
- [ ] Upstream tests that come with a commit are green in the `calling`, `session` and `chatsvc` crates
- [ ] Existing **Hub** and **Provider** tests stay green in the workspace run; where a commit and our own tests disagree, our tests win and the ledger says so
