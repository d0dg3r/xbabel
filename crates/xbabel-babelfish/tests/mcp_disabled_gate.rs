//! Seam: --mcp / run_stdio_mcp refuses when Babelfish is disabled.

use xbabel_babelfish::mcp::run_stdio_mcp;
use xbabel_core::ContextKind;
use xbabel_store::{BabelfishConfig, HubConfig, SqliteHubStore};

#[test]
fn run_stdio_mcp_refuses_when_babelfish_disabled() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let config = HubConfig {
        babelfish: BabelfishConfig {
            enabled: false,
            ..BabelfishConfig::default()
        },
        ..HubConfig::default()
    };

    let err = run_stdio_mcp(config, store, ContextKind::Work).expect_err("must refuse");
    assert!(
        err.to_string().contains("deaktiviert"),
        "unexpected error: {err}"
    );
}
