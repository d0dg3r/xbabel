# Feature Spec: Teams Engine Upstream Wave 3

**Status:** ready-for-agent

## Problem Statement

Upstream made 960 commits after `UPSTREAM_CURSOR` (`0e56d07a`) up to `fd078172` (30.12.2026). 882 of them have no verdict. Among them are faults our users can meet: a long 1:1 **Call** that loses screen share or hold, a second sign-in prompt right after signing in, a Teams Free status that cannot be set in every region.

## Solution

Take what applies, in slices that each end in a merged pull request, and give everything else a verdict. The order follows the dependencies: a trial of all 209 open commits in `calling`, `session` and `chatsvc` found 61 that apply as they are and 148 that conflict, many because the screen share rework is missing here. So the rework comes second, right after the small fixes.

## Tickets

- [01: Small fixes for sign-in and calls](issues/01-small-fixes.md) (`done`)
- [02: Screen share: the rework everything else builds on](issues/02-screen-share-rework.md) (`done`), after 01
- [03: Hold, and calls longer than five minutes](issues/03-hold-and-long-calls.md) (`done`), after 02
- [04: Joining meetings and the people in them](issues/04-joining-and-people.md) (`done`), after 02
- [05: Incoming video](issues/05-incoming-video.md) (`done`), after 02
- [06: Captions, recording and notices in a call](issues/06-captions-recording-notices.md) (`done`), after 02
- [07: Teams Free: calls, status and names](issues/07-teams-free.md) (`done`), after 02
- [08: Chat: nothing is lost or shown wrong](issues/08-chat-correctness.md) (`done`)
- [09: Windows and macOS sound, diagnostics, tests](issues/09-other-systems-and-diagnostics.md) (`ready-for-agent`), after 02
- [10: Hub: call volume and the new notices](issues/10-hub-volume-and-notices.md) (`done`), after 06
- [11: Voice messages](issues/11-voice-messages.md) (`ready-for-agent`), after 08
- [12: Meeting timer](issues/12-meeting-timer.md) (`ready-for-agent`), after 04
- [13: Merge two calls into one](issues/13-merge-calls.md) (`ready-for-agent`), after 03, 04
- [14: Breakout rooms and meeting options](issues/14-breakout-rooms.md) (`wontfix`)
- [15: A verdict for everything else, then the cursor moves](issues/15-verdicts-and-cursor.md) (`ready-for-agent`)
- [16: Owner live check](issues/16-owner-live-check.md) (`ready-for-human`)
- [17: Personal 1:1 Calls through the engine](issues/17-personal-calls-in-rust.md) (`done`), after 07
- [18: Late fixes from upstream](issues/18-late-fixes.md) (`done`), after 17
- [19: Hub: camera handover, tile widths, edit of a forward](issues/19-camera-handover-and-tile-widths.md) (`ready-for-agent`), after 10

## Order

```text
01 small fixes
08 chat correctness
02 screen share rework
   03 hold and long calls ----+
   04 joining and people -----+-- 13 merge calls
   |    12 timer
   05 incoming video
   06 captions and notices --- 10 Hub volume and notices
   07 Teams Free
   09 other systems
08 --- 11 voice messages
15 verdicts and cursor, last
```

## User Stories

1. As a **Call** participant, I want a 1:1 **Call** to keep screen share and hold for its whole length, so that I need not call again.
2. As a Teams user, I want one sign-in to be enough, so that I am not asked twice.
3. As a Teams Free user, I want to share my screen in a **Call** and set my status, so that I do not need the browser.
4. As a Teams user, I want to edit a message with files or cards, so that I need not open Teams for it.
5. As a **Call** participant, I want to set the volume of the **Call** and see that I speak while muted, so that others hear me and I hear them.
6. As a Teams user, I want to send and play voice messages.
7. As an organizer, I want a meeting timer, so that I can keep a meeting on time from the **Hub**.
8. As a maintainer, I want a verdict for every upstream commit, so that the next wave starts at the cursor.

## Implementation Decisions

- One upstream commit is one commit here, with an `Upstream:` trailer. Every adaptation is named in the ledger.
- Our tests and live findings win over upstream behaviour.
- Upstream's application shell stays out of tree ([ADR-0021](../../adr/0021-in-tree-teams-engine.md)). A **Hub** surface is written new.
- One pull request per ticket. Merging needs the owner's yes and green checks. The owner live check (16) blocks nothing.
- One ticket at a time in `calling`: they share the same files.
- Out of scope: breakout rooms and meeting options (ticket 14, owner, 2026-12-30), the upstream calendar, files and search pages, its command line, its Windows and macOS shell.

## Testing Decisions

- Per ticket: the upstream tests of its commits, the full `calling` run, the workspace run, Clippy, fmt and the guardrails.
- `dmabuf_loopback` and `pipewire_dmabuf` run only when the owner is at the machine.
- **Hub** checkboxes are red first, at the seam they name.
