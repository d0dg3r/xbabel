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

1. Identify the needed commit on the upstream library repository.
2. Cherry-pick or copy the minimal change into the matching path under this tree.
3. Update `IMPORT_SHA` only when you deliberately re-snapshot the whole import (ticket
   workflow / ADR-0019), not for every small cherry-pick.
4. Record the commit in [`UPSTREAM_LEDGER.md`](./UPSTREAM_LEDGER.md) as `taken`, `adapted` or
   `skipped`, and add an `Upstream: <sha>` trailer to the cherry-pick. The ledger shows where
   the next sync starts.

Workspace wiring points Cargo at these paths from the xbabel root workspace (ADR-0019);
a fresh clone needs no sibling checkout beside the **Hub**.