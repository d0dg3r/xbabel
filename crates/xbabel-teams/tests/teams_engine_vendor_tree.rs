//! Provider seam: in-tree Teams Engine vendor snapshot is present (ticket 01).

use std::path::{Path, PathBuf};

fn workspace_root() -> PathBuf {
    let mut dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    loop {
        let manifest = dir.join("Cargo.toml");
        if manifest.is_file() {
            let content = std::fs::read_to_string(&manifest).expect("read Cargo.toml");
            if content.contains("[workspace]") {
                return dir;
            }
        }
        assert!(dir.pop(), "workspace root not found");
    }
}

fn vendor_root(root: &Path) -> PathBuf {
    root.join("vendor/teams-engine")
}

const REQUIRED_PATHS: &[&str] = &[
    "crates/session/Cargo.toml",
    "crates/chatsvc/Cargo.toml",
    "crates/calling/Cargo.toml",
    "crates/calling/assets/selfie_segmentation_landscape.onnx",
    "crates/calling/assets/modnet_webcam_portrait_matting.onnx",
    "vendor/webrtc-sys/Cargo.toml",
    "vendor/libwebrtc/Cargo.toml",
    "vendor/deep_filter/Cargo.toml",
    "vendor/deep_filter/models/DeepFilterNet3_onnx.tar.gz",
    "NOTICE",
    "README.md",
    "IMPORT_SHA",
];

#[test]
fn teams_engine_vendor_tree_is_present() {
    let root = workspace_root();
    let vendor = vendor_root(&root);
    for rel in REQUIRED_PATHS {
        let path = vendor.join(rel);
        assert!(
            path.exists(),
            "missing in-tree Teams Engine path: {}",
            path.display()
        );
    }

    let sha = std::fs::read_to_string(vendor.join("IMPORT_SHA"))
        .expect("IMPORT_SHA readable")
        .trim()
        .to_string();
    assert_eq!(
        sha.len(),
        40,
        "IMPORT_SHA should be a 40-char git object id, got {:?}",
        sha
    );
    assert!(
        sha.chars().all(|c| c.is_ascii_hexdigit()),
        "IMPORT_SHA should be hexadecimal, got {:?}",
        sha
    );
}

/// Provider seam: workspace `session` / `chatsvc` / `calling` and WebRTC patches
/// resolve only under `vendor/teams-engine` (ticket 02).
#[test]
fn workspace_teams_engine_paths_are_in_tree_only() {
    let root = workspace_root();
    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).expect("read workspace Cargo.toml");

    const FORBIDDEN_SIBLING_TEAMS_LIB: &str = concat!("../", "rusty", "-", "teams");
    assert!(
        !manifest.contains(FORBIDDEN_SIBLING_TEAMS_LIB),
        "workspace Cargo.toml must not reference a sibling Teams library checkout"
    );

    for key in ["session", "chatsvc", "calling"] {
        let needle = format!("{key} = {{ path = \"vendor/teams-engine/crates/{key}\" }}");
        assert!(
            manifest.contains(&needle),
            "workspace.dependencies should define in-tree path for {key}"
        );
    }

    for vendor_crate in ["webrtc-sys", "libwebrtc"] {
        let needle = format!("{vendor_crate} = {{ path = \"vendor/teams-engine/vendor/{vendor_crate}\" }}");
        assert!(
            manifest.contains(&needle),
            "[patch.crates-io] should patch {vendor_crate} from vendor/teams-engine"
        );
    }
}