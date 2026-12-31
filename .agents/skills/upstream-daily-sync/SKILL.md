---
name: upstream-daily-sync
description: Daily briefing of new upstream library commits for the in-tree Teams Engine, and cherry-pick only after a yes. Use when the daily timer fired, the user asks what landed upstream, or a take wave is approved.
---

# Upstream daily sync

The daily run inventories upstream library `main` and writes a briefing. Cherry-pick starts only after a yes. Merge stays a human review. No automirror.

## Daily run (stop at the briefing)

1. Run `./scripts/upstream-inventory.sh` with no arguments. It fetches `main` into the XDG cache, using the clone URL in `vendor/teams-engine/README.md` and the cursor in `vendor/teams-engine/UPSTREAM_CURSOR`. Done when stdout lists every non-merge commit after the cursor, or the command exits non-zero.
2. Write that stdout to the inventory file under XDG state (`${XDG_STATE_HOME:-$HOME/.local/state}/xbabel/upstream-sync/inventory.tsv`).
3. Run `./scripts/upstream-briefing.sh --inventory <that file>`. Done when `briefing.md` exists in the same state directory.
4. Refine the briefing: each open vendored candidate gets take, adapt, or skip and a reason. Security first. A fix that needs a new Hub surface still proposes the engine side and names the surface as follow-up. Each open `browser`, `call-ui`, and `chat-ui` commit gets port, already, or skip and a reason against the Hub Chromium pipe, the call cockpit (1:1, group, meeting), and the Conversation / Channel stream. A `port` stays a proposal. Theme, i18n, docs, CI and remaining shell stay skip. Copying the upstream application shell is out of tree.
5. Show the maintainer the briefing. Stop. Do not cherry-pick, do not edit the ledger, do not open a pull request.

If inventory exits non-zero, leave the previous briefing in place and report the fetch failure.

## Take after a yes

Start only when the maintainer says yes to a wave or to named SHAs.

1. If a draft take pull request is already open, stop and say so. The briefing may still run.
2. For each accepted SHA, append a ledger `pending` row with `./scripts/upstream-ledger-pending.sh`.
3. Cherry-pick onto a branch. Move paths under `vendor/teams-engine`. Keep the upstream subject. Add the trailer `Upstream: <sha>`.
4. Adaptation rule: Hub tests and recorded live findings win; otherwise upstream's. Name every merge in the ledger.
5. Keep the upstream commit's own tests. Where we adapt, a failing test comes first at the Provider seam.
6. Keep the banned upstream product name out of the tree (ADR-0021). Guardrails and `./scripts/quality-gate.sh` must be green.
7. Write the owner live check as a ticket, not as a loose document. Create `docs/specs/<wave-slug>/spec.md` and `docs/specs/<wave-slug>/issues/01-owner-live-check.md` with `**Status:** ready-for-human` and one checkbox per behaviour the owner must try with a real **Account**. Name each taken SHA on its checkbox. A **Hub** surface that this take left as follow-up stays an open checkbox. Add the slug to `docs/specs/README.md` and `docs/FEATURES.md`. Done when the owner can tick the issue without reading the ledger.
8. Open a draft pull request. Do not merge. Review uses the latest Grok model.
9. Advance `vendor/teams-engine/UPSTREAM_CURSOR` to the upstream tip covered by this wave, in the same pull request. Leave the cursor when the wave is not a contiguous prefix after it; the ledger holds the taken SHAs.

Windows-only or macOS-only engine paths are taken as they are and marked `taken (not built here)`.
