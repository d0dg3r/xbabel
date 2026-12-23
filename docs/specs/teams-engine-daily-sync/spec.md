# Feature Spec: Teams Engine Daily Upstream Sync

**Status:** done

Follows [teams-engine-upstream-calls](../teams-engine-upstream-calls/spec.md) and [ADR-0021](../../adr/0021-in-tree-teams-engine.md). The daily run is recorded in [ADR-0041](../../adr/0041-daily-upstream-sync-proposes.md).

## Tickets

- [01: Inventory lists new upstream commits](issues/01-inventory-lists-new-commits.md) (`done`)
- [02: Inventory marks vendored paths and ledger rows](issues/02-inventory-marks-vendored-and-ledger.md) (`done`)
- [03: Briefing in XDG state, ledger stays put](issues/03-briefing-in-xdg-state.md) (`done`)
- [04: Agent skill for briefing and take-after-yes](issues/04-agent-skill-briefing-and-take.md) (`done`)
- [05: Daily user timer runs inventory and briefing](issues/05-daily-user-timer.md) (`done`)
- [06: First briefing of the backlog since the last sync](issues/06-first-briefing.md) (`done`)
- [07: Inventory marks browser, call UI, and chat UI](issues/07-inventory-marks-browser-call-chat.md) (`done`)
- [08: Briefing judges browser, 1:1, group, meeting, and chat UI](issues/08-briefing-judges-browser-call-chat.md) (`done`)
- [09: Backlog briefing includes browser, call, and chat UI](issues/09-backlog-briefing-browser-call-chat.md) (`done`)

## Problem Statement

The in-tree Teams Engine is a snapshot. Upstream library `main` keeps landing **Call**, **Session**, chat-service, media and security fixes. The last sync stopped at `112dac3a` (18.12.2026). Since then dozens of commits touch the vendored crates. Nobody looks every day, so the **Hub** drifts, and a later wave has to rediscover what already landed. ADR-0021 forbids an automirror: every take still needs a human review.

## Solution

Once a day a run on the maintainer workstation fetches upstream library `main`, lists every commit after the ledger cursor, and writes a briefing: take, adapt, port, already, or skip, security first. The briefing lives in XDG state, not in the git tree. Cherry-picks start only after the maintainer says yes to a wave or to named SHAs. The take lands as a draft pull request. Merge stays a human review. The fork of that library is not a source. The application shell of the upstream product stays out of tree. Browser sign-in, 1:1 and group **Call** UI, meeting UI, and **Conversation** / **Channel** UI are judged as **Hub** port candidates, not dropped as shell noise.

## User Stories

1. As a maintainer, I want a daily inventory of upstream library `main` after the ledger cursor, so that a fix that landed overnight is visible the next morning.
2. As a maintainer, I want the cursor to be the last known upstream SHA of the previous sync (`112dac3a` at the start of this cut), so that the first run covers the backlog and later runs cover only the day's growth.
3. As a maintainer, I want `IMPORT_SHA` left unchanged, so that a daily inventory is not a re-snapshot.
4. As a maintainer, I want every listed commit to carry its SHA, subject, and touched paths, so that I can see what the commit actually changed.
5. As a maintainer, I want a commit that touches a vendored path marked as a candidate, so that **Session**, chat-service, **Call** and media fixes are not buried under application-shell noise.
6. As a maintainer, I want a commit that touches only theme, i18n, docs, CI or release marked `shell`, so that the same out-of-tree noise does not return every day as an engine take.
7. As a maintainer, I want a commit that touches `crates/browser` or `crates/webview`, or whose subject names sign-in, Firefox, Zen or a browser, marked `browser`, so that browser integrations are visible beside engine candidates.
8. As a maintainer, I want a commit that touches `crates/app-call` or `crates/app-call-model`, or whose subject names a **Call**, meeting, share, gallery or caption, marked `call-ui`, so that 1:1, group and meeting UI land in the briefing.
9. As a maintainer, I want a commit that touches `crates/app-composer`, `crates/app-conversation`, `crates/app-sidebar`, `crates/app-cards`, `crates/app-viewers` or `crates/app-people`, or whose subject names chat, composer, mention, **Channel**, emoji, reaction, sidebar or profile, marked `chat-ui`, so that **Conversation** and **Channel** UI land in the briefing.
10. As a maintainer, I want a SHA already recorded in the ledger as `taken`, `adapted` or `skipped` marked as already decided, so that a finished decision is not proposed again.
11. As a maintainer, I want the vendored paths to be `crates/session`, `crates/chatsvc`, `crates/calling`, `vendor/webrtc-sys`, `vendor/libwebrtc` and `vendor/deep_filter`, so that the inventory matches the in-tree engine.
12. As a maintainer, I want the inventory to fetch into a cache outside the xbabel tree, so that a fresh clone still builds without a sibling checkout.
13. As a maintainer, I want the clone URL read from the vendor README, so that living scripts and specs stay free of the banned upstream product name.
14. As a maintainer, I want inventory tests to run against fixture repositories with no network, so that the gate stays offline and deterministic.
15. As a maintainer, I want a machine-readable inventory (one record per commit), so that the briefing and later tools read the same list.
16. As a maintainer, I want merge commits omitted from the candidate list, so that a cherry-pick names a real patch.
17. As a maintainer, I want the daily run to write a briefing under XDG state, so that the git tree stays clean until I say yes.
18. As a maintainer, I want the briefing to sort security fixes first, then other vendored candidates, then browser, call-ui and chat-ui, then remaining shell, so that a token or advisory fix is not waiting behind a refactor and a **Hub** port candidate is not waiting behind theme noise.
19. As a maintainer, I want each vendored candidate judged take, adapt, or skip with a reason, so that the briefing is a decision, not a dump of `git log`.
20. As a maintainer, I want a fix the **Hub** already uses, or can use without a new **Hub** surface, marked take or adapt, so that engine fixes are not blocked on UI work.
21. As a maintainer, I want a fix that needs a new **Hub** surface to still propose the engine side, with the surface named as follow-up, so that engine sync and UI work stay separate.
22. As a maintainer, I want the daily run to leave the ledger unchanged, so that a briefing never dirties `main`.
23. As a maintainer, I want new SHAs written to the ledger as `pending` only when I start a take wave, so that the ledger records work I accepted.
24. As a maintainer, I want the adaptation rule of the last sync kept: our behaviour wins where an xbabel test or a recorded live finding covers it, otherwise upstream's, so that Personal signalling, ScreenViewer modalities and the Transcript tap stay.
25. As a maintainer, I want each taken commit to keep the upstream subject and an `Upstream: <sha>` trailer, so that the ledger and git history name the same SHA.
26. As a maintainer, I want each taken commit to keep its own tests, so that the behaviour stays locked in our tree.
27. As a maintainer, I want the quality gate and the agent guardrails green on a take branch, so that a cherry-pick cannot land a red tree.
28. As a maintainer, I want the banned upstream product name kept out of the tree when a commit carries it, so that the ADR-0021 guardrail stays green.
29. As a maintainer, I want a draft pull request only after I say yes, so that the daily clock never opens a take on its own.
30. As a maintainer, I want an open draft pull request to block the next take run, while the briefing still runs, so that two waves do not stack unreviewed.
31. As a maintainer, I want merge of a take pull request to stay my review, so that ADR-0021's «no automirror» still holds.
32. As a maintainer, I want a user timer once a day in Europe/Zurich that runs inventory and briefing only, so that the clock never cherry-picks.
33. As a maintainer, I want a second run on the same tip to rewrite the same briefing, so that a retry does not invent a second decision list.
34. As a maintainer, I want the first run of this cut to brief the backlog since `112dac3a`, in waves, security first, so that the days since the last sync are not lost.
35. As a maintainer, I want Windows-only or macOS-only engine paths taken as they are and marked `taken (not built here)`, so that Linux CI is not asked to compile them.
36. As a maintainer, I want a commit whose only Hub effect is a new dependency recorded in the lock file, so that `--locked` builds keep working.
37. As a developer, I want the inventory and briefing commands documented next to the vendor sync notes, so that a later session can run them without rediscovering the cache path.
38. As a developer, I want the agent skill to read the inventory, write the briefing, and cherry-pick only after a yes, so that a fresh agent follows the same gate.
39. As a maintainer, I want the fork's own `main` ignored, so that fork-only commits are not treated as upstream library fixes.
40. As a maintainer, I want a fetch failure to leave the previous briefing in place and exit non-zero, so that a network blip does not look like «nothing new».
41. As a maintainer, I want the FEATURES inventory and the specs README to name this cut, so that the daily sync is visible beside the last engine sync.
42. As a maintainer, I want a `browser` commit judged `port`, `already`, or `skip` with a reason against the **Hub** Chromium pipe, so that a Firefox or Zen sign-in fix is not treated as an engine cherry-pick and not hidden.
43. As a maintainer, I want a `call-ui` commit judged `port`, `already`, or `skip` with a reason against the **Hub** call cockpit, 1:1 **Call**, group **Call** and meeting surface, so that a missing meeting control is named as follow-up work.
44. As a maintainer, I want a `chat-ui` commit judged `port`, `already`, or `skip` with a reason against the **Hub** **Conversation** and **Channel** stream, so that composer, mention, unread and profile behaviour is not skipped as application shell.
45. As a maintainer, I want a commit that is `already` on the **Hub** named as such, so that I can see the overlap instead of a silent skip.
46. As a maintainer, I want a `port` judgement to stay a proposal, so that daily sync never copies the upstream application shell into the **Hub**.

## Implementation Decisions

- **Source:** upstream library `main` of the public original repository. The clone URL lives in the vendor README (ADR-0021 allowlist). The fork remotes are out of scope.
- **Cursor:** a file in the vendor tree holds the last upstream SHA a completed sync covered. Initial value is the full object id of `112dac3a`. The cursor is not `IMPORT_SHA`. The cursor advances in the take pull request, not in the daily briefing.
- **Inventory command:** lists commits after the cursor up to fetched `main`, no merges. Each record: SHA, subject, bucket, ledger flag, paths. Cache directory sits under XDG cache, outside the git tree.
- **Buckets:** `vendored` wins when any vendored path is touched. Else `browser` for `crates/browser` or `crates/webview`, or a subject that names sign-in, Firefox, Zen, browser or webview. Else `call-ui` for `crates/app-call` or `crates/app-call-model`, or a subject that names a call, meeting, share, gallery or caption. Else `chat-ui` for `crates/app-composer`, `crates/app-conversation`, `crates/app-sidebar`, `crates/app-cards`, `crates/app-viewers` or `crates/app-people`, or a subject that names chat, composer, mention, channel, emoji, reaction, sidebar or profile. Else `shell` (theme, i18n, docs, CI, release, remaining application crates).
- **Vendored paths:** `crates/session`, `crates/chatsvc`, `crates/calling`, `vendor/webrtc-sys`, `vendor/libwebrtc`, `vendor/deep_filter`. A vendored commit is an engine take candidate. A `browser`, `call-ui` or `chat-ui` commit is a **Hub** port candidate.
- **Ledger:** [`vendor/teams-engine/UPSTREAM_LEDGER.md`](../../../vendor/teams-engine/UPSTREAM_LEDGER.md) stays the decision record. Daily run reads it. Take wave writes `pending`, then `taken` / `adapted` / `skipped`.
- **Briefing:** written under XDG state. Security-looking subjects and advisory bumps sort first, then vendored, then browser, then call-ui, then chat-ui, then shell. The daily clock writes a deterministic first-pass briefing. The agent skill refines vendored commits as take / adapt / skip, and browser / call-ui / chat-ui commits as port / already / skip, with reasons. Neither step cherry-picks. ADR-0002 keeps the upstream application shell out of the vendor tree; a port is later **Hub** work on the **Hub**'s own GPUI surfaces.
- **Take path:** after a yes, cherry-pick onto a branch, adapt, keep upstream tests, run guardrails and the quality gate, open a draft pull request. Review uses the latest Grok model. The maintainer merges.
- **Name ban:** living docs say «upstream library». The banned product name stays in ADR, NOTICE, and the vendor README.
- **Timer:** a systemd user timer, daily, Europe/Zurich. It runs inventory and the deterministic briefing. It does not start a take.

## Testing Decisions

- **Seam:** the inventory command and the briefing command, observed through their stdout, exit code, and the files they write. Fixture git repositories stand in for upstream. No network in tests.
- A good test names one observable behaviour: commits after the cursor appear; a commit at or before the cursor does not; a vendored path is marked candidate; a browser path is marked `browser`; a call-ui path is marked `call-ui`; a chat-ui path is marked `chat-ui`; a theme-only application path stays `shell`; a ledger SHA is marked decided; the daily briefing writes XDG state and leaves the ledger bytes unchanged; a fetch failure exits non-zero.
- Prior art: `scripts/test-guardrail-*.sh` and `scripts/test-worktree-prep.sh` (fixture trees, no cargo).
- Take work keeps the last sync's seam: the upstream commit's own tests, Teams and Jitsi **Provider** tests, `./scripts/quality-gate.sh`.

## Out of Scope

- An automatic mirror of upstream, or a merge without review.
- Fork-only commits.
- Copying the upstream application shell, browser crate or webview crate into the vendor tree or into the **Hub**.
- Building the **Hub** port of a `port` judgement in the same daily run.
- An `IMPORT_SHA` bump or a fresh snapshot.
- New **Hub** surfaces for engine abilities that need one, except naming them as follow-up in the briefing.
- Watching any repository other than the upstream library `main`.

## Further Notes

- The last sync ledger ends at the 18.12.2026 library tip `112dac3a`. The first briefing of this cut is the backlog after that SHA.
- A take still follows the cherry-pick notes in the vendor README: paths moved under the vendor tree, `Upstream: <sha>` trailer, ledger row.
