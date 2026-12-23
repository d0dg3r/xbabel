# webrtc-sys-build 0.3.21 patches

Upstream: crates.io `webrtc-sys-build 0.3.21` (livekit/rust-sdks), the build dependency that this tree actually resolves for `vendor/webrtc-sys`. Wired in via `[patch.crates-io]` in the root `Cargo.toml`.

The vendored `webrtc-sys` crate still asks for `webrtc-sys-build` 0.3.19 (`WEBRTC_TAG` `webrtc-89d790b`). The lockfile already resolved 0.3.21 (`WEBRTC_TAG` `webrtc-a545de4`) before this patch, and every xbabel build links that prebuilt. Vendoring 0.3.19 would silently change the linked libwebrtc tag, so this tree vendors the resolved 0.3.21 crate and pins hashes for `webrtc-a545de4`.

## Changed files

| File | Change | Why |
|---|---|---|
| `Cargo.toml`, `src/lib.rs` | add `sha2`; pin SHA-256 of each prebuilt libwebrtc archive and verify the download against it | crates.io extracts the LiveKit release zip with no integrity check and trusts any pre-existing shared cache dir. A swapped or corrupted asset would be linked into the app. `download_webrtc` now hashes the download against a pinned table (`expected_sha256`), fails the build on mismatch or when no hash is pinned, and only reuses a cached extraction that carries a matching verification stamp |
