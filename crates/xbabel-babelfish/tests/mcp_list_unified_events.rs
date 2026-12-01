//! Seam: MCP list_unified_events returns calendar window without secrets.

use serde_json::json;
use xbabel_babelfish::mcp::McpServer;
use xbabel_core::{AccountId, ContextKind, ProviderKind, UnifiedEvent};
use xbabel_store::{AccountConfig, HubConfig, HubStore, SqliteHubStore};

fn config_with_accounts() -> HubConfig {
    HubConfig {
        accounts: vec![
            AccountConfig {
                id: AccountId("acc-work".into()),
                display_name: "Work".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: AccountId("acc-personal".into()),
                display_name: "Personal".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            },
        ],
        ..HubConfig::default()
    }
}

#[test]
fn list_unified_events_returns_range_without_secrets() {
    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    store
        .upsert_unified_event(&UnifiedEvent {
            id: "ev-1".into(),
            title: "Standup".into(),
            start_epoch_secs: 1_700_001_000,
            end_epoch_secs: 1_700_004_600,
            source_accounts: vec![AccountId("acc-work".into())],
            meeting_links: vec![],
            ..UnifiedEvent::default()
        })
        .expect("upsert");

    let mut server = McpServer::new(config_with_accounts(), store);
    let result = server
        .call_tool(
            "list_unified_events",
            &json!({
                "from": "1700000000",
                "to": "1700100000"
            }),
        )
        .expect("list_unified_events");

    let arr = result.as_array().expect("array");
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["id"], "ev-1");
    assert_eq!(arr[0]["title"], "Standup");
    let dumped = result.to_string();
    assert!(!dumped.contains("token"));
    assert!(!dumped.contains("etag"));
    assert!(!dumped.contains("remote_href"));
}

#[test]
fn list_unified_events_filters_by_context_id() {
    let mut store = SqliteHubStore::open_in_memory().expect("open store");
    store
        .upsert_unified_event(&UnifiedEvent {
            id: "ev-work".into(),
            title: "Standup".into(),
            start_epoch_secs: 1_700_001_000,
            end_epoch_secs: 1_700_004_600,
            source_accounts: vec![AccountId("acc-work".into())],
            meeting_links: vec![],
            ..UnifiedEvent::default()
        })
        .expect("upsert work");
    store
        .upsert_unified_event(&UnifiedEvent {
            id: "ev-personal".into(),
            title: "Dentist".into(),
            start_epoch_secs: 1_700_002_000,
            end_epoch_secs: 1_700_005_600,
            source_accounts: vec![AccountId("acc-personal".into())],
            meeting_links: vec![],
            ..UnifiedEvent::default()
        })
        .expect("upsert personal");

    let mut server = McpServer::new(config_with_accounts(), store);
    let result = server
        .call_tool(
            "list_unified_events",
            &json!({
                "context_id": "Work",
                "from": "1700000000",
                "to": "1700100000"
            }),
        )
        .expect("list_unified_events");

    let arr = result.as_array().expect("array");
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["id"], "ev-work");
    assert_eq!(arr[0]["title"], "Standup");
}
