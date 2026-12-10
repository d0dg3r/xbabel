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
    let manifest =
        std::fs::read_to_string(root.join("Cargo.toml")).expect("read workspace Cargo.toml");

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
        let needle =
            format!("{vendor_crate} = {{ path = \"vendor/teams-engine/vendor/{vendor_crate}\" }}");
        assert!(
            manifest.contains(&needle),
            "[patch.crates-io] should patch {vendor_crate} from vendor/teams-engine"
        );
    }
}

fn hub_cargo_manifests(root: &Path) -> Vec<PathBuf> {
    let mut manifests = vec![root.join("Cargo.toml")];
    let crates_dir = root.join("crates");
    if let Ok(entries) = std::fs::read_dir(&crates_dir) {
        for entry in entries.flatten() {
            let manifest = entry.path().join("Cargo.toml");
            if manifest.is_file() {
                manifests.push(manifest);
            }
        }
    }
    manifests
}

fn living_onboarding_doc_paths(root: &Path) -> Vec<String> {
    let mut paths = vec!["README.md".to_string(), "AGENTS.md".to_string()];
    for extra in ["docs/HANDOFF.md", "docs/skills.md"] {
        if root.join(extra).is_file() {
            paths.push(extra.to_string());
        }
    }
    let research = root.join("docs/research");
    if let Ok(entries) = std::fs::read_dir(research) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "md") {
                paths.push(format!(
                    "docs/research/{}",
                    path.file_name().unwrap().to_string_lossy()
                ));
            }
        }
    }
    paths
}

/// Clone-only gate: Hub `Cargo.toml` files must not point at a sibling Teams library checkout (ticket 05).
#[test]
fn hub_cargo_manifests_have_no_sibling_teams_library_paths() {
    let root = workspace_root();
    const FORBIDDEN_SIBLING_TEAMS_LIB: &str = concat!("../", "rusty", "-", "teams");

    for manifest in hub_cargo_manifests(&root) {
        let content = std::fs::read_to_string(&manifest).expect("read Cargo.toml");
        assert!(
            !content.contains(FORBIDDEN_SIBLING_TEAMS_LIB),
            "Cargo manifest {} must not reference a sibling Teams library checkout",
            manifest.strip_prefix(&root).unwrap().display()
        );
    }
}

/// True when `content` names an owner-qualified `<owner>/teams-engine` path or URL.
/// Only the in-tree `vendor/teams-engine` does not count (same rule as `scripts/lib/teams-engine-clone-only.sh`).
fn names_external_teams_engine_checkout(content: &str) -> bool {
    const NEEDLE: &str = "/teams-engine";
    content.match_indices(NEEDLE).any(|(at, _)| {
        let in_tree = content[..at].ends_with("vendor");
        let longer_name = content[at + NEEDLE.len()..]
            .chars()
            .next()
            .is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '-');
        !in_tree && !longer_name
    })
}

#[test]
fn external_teams_engine_checkout_detection_ignores_vendor_tree() {
    assert!(names_external_teams_engine_checkout(
        "git clone https://forge.example/some-org/teams-engine"
    ));
    assert!(!names_external_teams_engine_checkout(
        "lives in vendor/teams-engine/crates"
    ));
    assert!(!names_external_teams_engine_checkout(
        "some-org/teams-engine-extras"
    ));
}

/// Clone-only gate: living onboarding docs must not instruct a sibling Teams library checkout (ticket 05).
#[test]
fn living_onboarding_docs_do_not_require_sibling_teams_library_checkout() {
    let root = workspace_root();
    const FORBIDDEN_SIBLING_TEAMS_LIB: &str = concat!("../", "rusty", "-", "teams");

    for rel in living_onboarding_doc_paths(&root) {
        let path = root.join(&rel);
        let content = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        assert!(
            !content.contains(FORBIDDEN_SIBLING_TEAMS_LIB),
            "living doc {rel} must not reference sibling Teams library path"
        );
        assert!(
            !names_external_teams_engine_checkout(&content),
            "living doc {rel} must not document an external Teams library checkout beside the Hub"
        );
    }
}
