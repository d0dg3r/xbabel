# In-Tree Teams Engine

The Teams **Provider** still compiles in the library crates `session`, `chatsvc`, and `calling` (plus the WebRTC / DeepFilter vendor trees those crates need), but they live **inside** the xbabel repo under `vendor/teams-engine/`. A fresh clone builds without any sibling checkout. This supersedes ADR-0018’s ownership that those libraries stay outside xbabel and are consumed via `../` path dependencies. The **Hub**-only window, dual **Account**s, capability contracts, and «no application shell» boundary from ADR-0002 / ADR-0018 stay; only the source location and naming scrub change.

## Considered Options

- **Keep sibling path deps** (`../` external library repo): rejected — the **Hub** must be a complete own codebase; pin drift and missing checkouts break builds.
- **git submodule / published crates**: rejected for this cut — a submodule is still a second tree; registry packages are not «one codebase».
- **Fork or vendor the application shell**: rejected (ADR-0002) — only the library + media vendor trees move in-tree.
- **Hard erase of provenance in ADR/NOTICE**: rejected — MIT/Apache notices and an import SHA must remain; the product/code tree otherwise must not carry the old project name.

## Consequences

- Import is a source snapshot of `session`, `chatsvc`, `calling`, and `vendor/{webrtc-sys,libwebrtc,deep_filter}` (including Call ONNX / DeepFilter model assets) at git object id **`cbff89ccedd59fa69f120bfdbc9adbce3e5750d1`** (`vendor/teams-engine/IMPORT_SHA`); no `target/` or build artefacts. Crate package names stay `session` / `chatsvc` / `calling` so occasional upstream cherry-picks stay tractable.
- Those crates are xbabel workspace members; root `[workspace.dependencies]` and `[patch.crates-io]` point only at in-tree paths. The Hub facade re-export is `teams_engine` (not a former upstream-branded module name).
- Living docs and agent steering are scrubbed of the old project name; `scripts/check-agent-guardrails.sh` bans `rusty-teams` / `rusty_teams` except allowlisted ADR + `vendor/teams-engine/NOTICE` (and the vendor README used for cherry-pick notes). Git history is not rewritten.
- Upstream fixes are pulled by **manual cherry-pick** when needed — no automirror. WebRTC **prebuilt** binaries still download at first build via LiveKit `webrtc-sys-build` (or `LK_CUSTOM_WEBRTC`); that network step is unchanged and out of this decision’s scope.
- Personal Wave‑2 capture and Hub-seam refactors are **not** part of this cut — only self-contained ownership + scrub.
- ADR-0018 remains the product-behaviour record until a follow-up doc pass folds its still-valid Call / Personal bullets into living specs; its «libraries stay in the sibling repo» ownership is obsolete.
