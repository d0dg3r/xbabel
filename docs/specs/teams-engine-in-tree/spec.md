# Feature Spec: In-Tree Teams Engine (Self-Contained Codebase)

**Status:** ready-for-agent

## Problem Statement

Building and shipping the **Hub** still requires a sibling checkout of an external Teams library tree. Path dependencies and patches point outside the xbabel repo, so a fresh clone is not enough: the wrong revision, a missing neighbour, or silent pin drift (for example a `LocalShare` type change) breaks the Teams **Provider** and native **Call** stack. The working tree and living docs still name that external project, which obscures that the **Hub** should own a complete, self-contained codebase.

## Solution

Bring the Teams library crates the **Provider** already uses (`session`, `chatsvc`, `calling`) and the WebRTC / DeepFilter vendor trees they need into the xbabel repository under a clearly named in-tree Teams Engine vendor area. Wire the workspace so a clone builds without any sibling path. Scrub the living tree of the old external project name (code, comments, agent docs, specs), keep provenance only in the superseding ADR and vendor NOTICE, rename the **Provider** re-export facade to `teams_engine`, document the import SHA and manual cherry-pick process, and enforce the scrub with a guardrail allowlist. Observable Teams **Provider** and **Hub** behaviour for Org chat and Org **Call**s stays the same; this cut is ownership and naming, not a new product surface.

## User Stories

1. As a developer, I want a fresh clone of xbabel alone to resolve and build the Teams **Provider** libraries, so that I do not need a sibling repository beside the Hub.
2. As a developer, I want `session`, `chatsvc`, and `calling` to live inside the xbabel tree, so that the native Teams chat and **Call** engine is part of this codebase.
3. As a developer, I want the WebRTC binding vendor trees and the DeepFilter vendor tree required by `calling` to live in the same in-tree vendor area, so that **Call** media, screen share, and noise suppression still compile.
4. As a developer, I want Call-related model assets (ONNX / DeepFilter packages) included in that import, so that noise-suppression and related **Call** features do not need a separate fetch from the old sibling tree.
5. As a developer, I want workspace membership and dependency inheritance for those crates merged into the xbabel workspace, so that `workspace = true` crates resolve cleanly without a nested second workspace.
6. As a developer, I want crates.io patches for the WebRTC crates to point only at the in-tree vendor copies, so that no build step consults a path outside this repository.
7. As a developer, I want the Cargo package names `session`, `chatsvc`, and `calling` preserved, so that occasional upstream cherry-picks stay tractable.
8. As a developer, I want the import to be a clean source snapshot (no build `target` artefacts), so that the repository stays clone-sized and reproducible.
9. As a developer, I want the import SHA recorded in the Teams Engine vendor README and the superseding ADR, so that provenance of the snapshot is auditable.
10. As a developer, I want MIT/Apache license and copyright notices copied into the vendor NOTICE area, so that redistribution stays compliant without claiming false authorship.
11. As a developer, I want a short Teams Engine vendor README that explains what is vendored and that upstream fixes are applied by manual cherry-pick (no automirror), so that future sync work has a single entry point.
12. As a developer, I want occasional cherry-picks from upstream library history when a **Call** or chat fix is needed, so that the Hub can absorb media/signaling fixes without living on a permanent sibling path.
13. As a maintainer, I want ADR-0019 to record that in-tree ownership supersedes ADR-0018’s sibling-path ownership, so that the architectural «why» matches the tree.
14. As a maintainer, I want living specs and agent steering that still describe sibling path pins rewritten to in-tree Teams Engine language, so that agents do not reintroduce external checkouts.
15. As a maintainer, I want the working tree (code, comments, living docs) free of the old external project name strings, so that the Hub presents as one owned codebase.
16. As a maintainer, I want provenance of that former upstream to remain only in allowlisted ADR and vendor NOTICE (and the vendor README used for cherry-pick notes), so that compliance and sync remain possible.
17. As a maintainer, I want Git history left intact (no history rewrite), so that past commits stay honest while the current tree is scrubbed.
18. As a developer, I want the Teams **Provider** facade module renamed to `teams_engine`, so that tests and adapters no longer import a branded upstream module name.
19. As a developer, I want existing **Provider** and **HubController** behaviours for Org **Conversation**s and Org **Call**s to keep passing after the move, so that ownership change does not silently regress product seams.
20. As a developer, I want `check-agent-guardrails` to fail when the old external project name strings reappear outside the allowlist, so that the scrub cannot regress unnoticed.
21. As a developer, I want Guardrails plus the quality gate green on a tree that has no sibling checkout present, so that «self-contained» is proven by the same gate the project already trusts.
22. As a developer, I want first-build download of LiveKit WebRTC prebuilt binaries (or `LK_CUSTOM_WEBRTC`) to remain as today, so that this cut does not expand into vendoring multi-hundred-megabyte native archives.
23. As a product owner, I want Personal Wave‑2 **Call**/signaling capture left out of this cut, so that self-containment ships without blocking on uncaptured Personal surfaces.
24. As a product owner, I want no redesign of **Hub** chrome, **Call** cockpit layout, or **Settings** studio in this cut, so that scope stays ownership-only.
25. As a developer, I want agents and humans to treat the application shell of any external Teams client as still out of tree (ADR-0002), so that only libraries and media vendors are imported.
26. As a developer, I want documentation to state clearly that Meet, Zoom, Jitsi, Nextcloud Talk, and BigBlueButton remain on the **MeetingStage**, so that in-tree `calling` is not mistaken for every meeting **Provider**.
27. As a CI operator, I want CI instructions and scripts that assumed a sibling path updated or removed, so that automation matches clone-only builds.
28. As a developer, I want a failed missing-sibling scenario to be impossible after the cut (paths simply do not exist), so that onboarding docs stop explaining how to place two repos side by side for Teams.

## Implementation Decisions

- **ADR-0019** governs this cut: in-tree Teams Engine ownership supersedes ADR-0018’s sibling-path ownership; Hub-only window, dual **Account**s, capability contracts, and «no application shell» remain.
- **Vendor layout:** One in-tree vendor area named for the Teams Engine holds the library crates and the WebRTC / DeepFilter vendor trees (plus required model assets). It is not mixed into `xbabel-*` Hub crates.
- **Workspace wiring:** Those library crates become workspace members; required `[workspace.dependencies]` entries are merged into the Hub workspace; crates.io patches for WebRTC crates point only in-tree; DeepFilter path deps are rewritten to the new vendor location.
- **Package names** `session`, `chatsvc`, `calling` stay unchanged to keep cherry-picks cheap.
- **Snapshot policy:** Import the currently working sibling revision at cut time; record that SHA in ADR/vendor README; do not reset to stale documented pins.
- **Copy hygiene:** Source and assets only; exclude build artefact directories; ignore vendor build outputs going forward.
- **Facade rename:** **Provider** re-export module becomes `teams_engine` (re-exports the same three crates).
- **Naming scrub:** Living tree must not contain the old external project name; allowlist limited to ADR provenance and vendor NOTICE/README.
- **Guardrail:** Mechanical ban in the agent guardrails script for the scrubbed strings, with that allowlist.
- **Sync policy:** Manual cherry-pick only; no automirror script in this cut.
- **WebRTC prebuilts:** Unchanged LiveKit download-at-first-build (or custom local path env); not part of repository contents.
- **Product behaviour:** No intentional change to Teams Org **Provider** contracts, Org **Call** surfaces, zero-token **Session** rules, or **MeetingStage** routing for non-native meetings.

## Testing Decisions

- **What makes a good test:** Assert observable ownership and wiring outcomes — in-tree resolution, facade name, guardrail failure on banned strings, and continued green behaviour at existing **Provider** / **HubController** seams — not private layout of vendor files or byte-identical upstream trees.
- **Primary seam — Workspace / Build:** After the cut, with no sibling checkout available to the build, Guardrails and the quality gate succeed. This is the highest proof of self-containment.
- **Secondary seam — Provider facade:** `teams_engine` exposes the library crates; existing Teams **Provider** / org-call mapping tests that already lock Hub-facing behaviour stay green (including share-label mapping where relevant).
- **Tertiary seam — Guardrails:** Introducing a banned string outside the allowlist fails `check-agent-guardrails`.
- **Prior art:** Workspace path/`[patch.crates-io]` usage for the former sibling vendors; `xbabel-teams` facade tests; `scripts/check-agent-guardrails.sh` glossary and catalog bans; org-call mapping tests in the Teams **Provider** crate; quality-gate script as the release bar.

## Out of Scope

- Personal Wave‑2 (`teams.live.com` signaling, Trouter, TURN, Personal native **Call**s).
- Vendoring or caching LiveKit WebRTC prebuilt binaries for fully offline first builds.
- Importing any external Teams **application shell**, GPUI app crates, or MCP from that tree.
- Renaming Cargo packages `session` / `chatsvc` / `calling`.
- Large Hub UI refactors (**Settings** studio, **Call** cockpit chrome, chat transcript).
- Splitting oversized Hub modules or deduplicating unrelated test helpers.
- Rewriting Git history to erase the old name from past commits.
- Changing zero-token **Session** policy, keyring storage, or **HubBackup** format.

## Further Notes

- Domain vocabulary: **Hub**, **Provider**, **Account**, **Session**, **Conversation**, **Channel**, **Call**, **MeetingStage**, **DirectoryPerson**, **InterfaceLanguage** (ADR-0002, ADR-0003, ADR-0004, ADR-0015, ADR-0018 product behaviour, **ADR-0019** ownership).
- Test seams agreed for this spec: (1) workspace/build clone-only gate, (2) `teams_engine` **Provider** facade + existing behaviour tests, (3) guardrail scrub ban.
- Follow-up doc pass may fold still-valid ADR-0018 product bullets into living specs once ownership text is obsolete; deleting or fully replacing ADR-0018 content is tracked with the scrub tickets, not as a silent drive-by.
