# Teams Engine (in-tree vendor snapshot)

This tree holds the Teams **Provider** library crates and the WebRTC / DeepFilter
vendor dependencies they need, vendored inside xbabel so a fresh clone does not
require a sibling checkout. It is an **upstream library snapshot**, not a second
application product.

## Import provenance

| Field | Value |
|-------|--------|
| Upstream snapshot SHA | `cbff89ccedd59fa69f120bfdbc9adbce3e5750d1` (`IMPORT_SHA`) |
| Policy | Manual cherry-pick only — no automirror |
| Upstream library | `https://github.com/danieldaeschle/rusty-teams.git` (`main`) |

## Layout

| Path | Contents |
|------|----------|
| `crates/session` | Teams session / auth library crate |
| `crates/chatsvc` | Chat service library crate |
| `crates/calling` | Native call stack library crate (includes `assets/` ONNX and caption assets) |
| `vendor/webrtc-sys` | LiveKit-style unsafe libwebrtc bindings |
| `vendor/webrtc-sys-build` | libwebrtc download helper; pins SHA-256 of the prebuilt archive this tree links |
| `vendor/libwebrtc` | Safe libwebrtc API used by `calling` |
| `vendor/deep_filter` | DeepFilter noise suppression (includes `models/`) |

Build output directories (`target/`) and VCS metadata are intentionally omitted from
the snapshot.

## Syncing fixes from upstream

Daily inventory and a daily briefing propose what landed on upstream library `main`, including browser sign-in, Call UI, and chat UI as Hub port candidates.
Cherry-pick starts only after a yes. Policy stays manual cherry-pick, no automirror. The upstream application shell is not copied.

1. Run `./scripts/upstream-inventory.sh` (fetch into the XDG cache, cursor in
   [`UPSTREAM_CURSOR`](./UPSTREAM_CURSOR)).
2. Run `./scripts/upstream-briefing.sh` on that inventory. The briefing lives in XDG
   state, not in this tree.
3. After a yes, cherry-pick or copy the minimal change into the matching path under
   this tree.
4. Update `IMPORT_SHA` only when you deliberately re-snapshot the whole import (ticket
   workflow / ADR-0019), not for every small cherry-pick.
5. Record the commit in [`UPSTREAM_LEDGER.md`](./UPSTREAM_LEDGER.md) as `taken`, `adapted` or
   `skipped`, and add an `Upstream: <sha>` trailer to the cherry-pick. The ledger shows where
   the next sync starts.
6. Write the owner live check as `docs/specs/<wave-slug>/issues/01-owner-live-check.md`
   (`ready-for-human`) with one checkbox per behaviour to try. A loose note is not enough.

Workspace wiring points Cargo at these paths from the xbabel root workspace (ADR-0019);
a fresh clone needs no sibling checkout beside the **Hub**.
