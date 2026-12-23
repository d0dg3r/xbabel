# nokhwa-core 0.1.9 patches

Upstream: crates.io `nokhwa-core 0.1.9`. Wired in via `[patch.crates-io]` in the root `Cargo.toml`.

This vendored patch fixes upstream nokhwa issue 256: `RequestedFormatType::Closest` must read frame rates of the chosen supported resolution, not of the originally requested size.

| File | Change |
|---|---|
| `src/types.rs` | `fulfill` for `Closest` selects frame rates advertised for the chosen supported resolution and requested pixel format |
