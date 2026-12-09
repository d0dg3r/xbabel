# Feature Spec: Review Follow-ups after the Responsiveness Specs

**Status:** done. Four tickets under `issues/`: 01 ∥ 03 ∥ 04, 01 → 02 (2026-12-09).

Follows [network-off-the-hub-tick](../network-off-the-hub-tick/spec.md) and [network-off-the-ui-callbacks](../network-off-the-ui-callbacks/spec.md).

## Problem Statement

The two responsiveness specs left four loose ends:

| Loose end | Where it shows |
| --- | --- |
| Seven judgement calls from the Standards review of `network-off-the-ui-callbacks` | duplicated background calendar fetch, a hand-built live source set, tray round bookkeeping outside its type, a loose `(events, synced, errors)` triple, a background job started only to return a known error, an undocumented Org-only trait method, a stray error literal |
| Drawing **Settings** costs about 18 ms per frame (p50), every other section 2–5 ms | every `frame-budget.sh` run since 2026-12-09; it is the only section over the 16 ms budget |
| The event search keys each search row to the implicit rowid of `unified_events`, which has a text key | an explicit `VACUUM` on `hub.sqlite` may renumber those rowids, and search then points at the wrong **UnifiedEvent**s |
| `scripts/check-agent-guardrails.sh` writes fixed files `/tmp/xbabel-guard-*.txt` | two worktrees running it at once overwrite each other's files, so a run fails with a bare `FAIL` and passes on retry |

## Solution

Clean up the seven review findings without changing behaviour. Find what makes **Settings** expensive to draw and bring it under the budget. Make the event search survive a `VACUUM`. Give every guardrails run its own temporary directory.

## User Stories

1. As a user, I want **Settings** to draw as fast as the other sections, so that scrolling and typing there feel as quick as elsewhere.
2. As a user, I want calendar search to find the right **UnifiedEvent**s even after someone compacted `hub.sqlite`, so that a maintenance step does not break search.
3. As a developer, I want guardrails runs in parallel worktrees not to disturb each other, so that a red run always means a real finding.
4. As a developer, I want the code of the last spec to read as one shape per job, so that the next change has one place to go.

## Implementation Decisions

- **Review findings (ticket 01).** One helper starts a background calendar fetch for both the sync and the refetch. `xbabel-mail` exports the live source id set that its sync already computes, and the **Hub** uses it. `PresenceChoiceRound` owns its bookkeeping (begin, note an answer, settled). A `FetchedCalendar` value carries events, synced sources and errors, like `FetchedPersonMail`. A **Presence** request whose answer is known at once is ready without a background job. The Org-only `take_own_presence` on the **Presence** contract stays, with a doc comment saying why it is on the shared contract. The error literal follows the convention of its module. No behaviour changes; the existing tests stay green unchanged.
- **Settings drawing (ticket 02).** Attribute first (`docs/agents/frame-budget.md`), then fix what the attribution names. Target: **Settings** draw p95 within 16 ms in `frame-budget.sh 3 3`.
- **Search after VACUUM (ticket 03).** Search rows key to a rowid that `VACUUM` keeps, which means an `INTEGER PRIMARY KEY` on the event side or an equivalent. An existing store migrates once, inside the existing migration step.
- **Guardrails temp files (ticket 04).** Each run creates its own directory with `mktemp -d` and removes it on exit. No fixed path under `/tmp` is left in the script.

## Testing Decisions

- Ticket 01 is a refactor: the existing **Hub** and crate tests are the safety net, and no test changes its assertions.
- Ticket 02 is measured with `scripts/dev/frame-budget.sh`. A **Hub** test is added only if the fix changes controller state.
- Ticket 03 tests at the `xbabel-store` seam: insert events, delete some so rowids have gaps, run `VACUUM`, reopen, and search by title.
- Ticket 04 is checked by two guardrails runs at the same time from two worktrees, both green.

## Out of Scope

- New features in **Settings**, or a visual redesign of it.
- Running `VACUUM` from xbabel itself.
- The edge case where a background sync half panics and «Jetzt synchronisieren» stays busy (it existed before these specs).
