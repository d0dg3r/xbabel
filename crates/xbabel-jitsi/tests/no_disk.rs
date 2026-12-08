//! Zero-token rule (ADR-0004 / ADR-0018): nothing from a Jitsi session is written to disk.
//! The Provider's sources hold no file-system write path at all.

const WRITE_PATHS: &[&str] = &[
    "std::fs",
    "tokio::fs",
    "fs::write",
    "File::create",
    "OpenOptions",
    "rusqlite",
    "keyring",
];

#[test]
fn the_jitsi_provider_has_no_file_system_write_path() {
    let src = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
    let mut checked = 0;
    for entry in std::fs::read_dir(src).unwrap() {
        let path = entry.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        for banned in WRITE_PATHS {
            assert!(!text.contains(banned), "{} uses {banned}", path.display());
        }
        checked += 1;
    }
    assert!(checked > 5, "only {checked} source files found");
}
