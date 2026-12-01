//! Seam: MCP list_accounts returns Account metadata without tokens.

use serde_json::json;
use xbabel_babelfish::mcp::McpServer;
use xbabel_core::{AccountId, ContextKind, ProviderKind};
use xbabel_store::{AccountConfig, HubConfig, SqliteHubStore};

#[test]
fn list_accounts_omits_tokens_and_filters_by_context() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: AccountId("acc-work".into()),
                display_name: "Work Matrix".into(),
                provider: ProviderKind::Matrix,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: AccountId("acc-personal".into()),
                display_name: "Personal".into(),
                provider: ProviderKind::Slack,
                context: ContextKind::Personal,
            },
        ],
        ..HubConfig::default()
    };
    let mut server = McpServer::new(config, store);

    let result = server
        .call_tool("list_accounts", &json!({ "context_id": "Work" }))
        .expect("list_accounts");

    let arr = result.as_array().expect("array");
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["id"], "acc-work");
    assert_eq!(arr[0]["context_id"], "Work");
    assert_eq!(arr[0]["provider"], "Matrix");
    let dumped = result.to_string();
    assert!(!dumped.contains("token"));
    assert!(!dumped.contains("secret"));
    assert!(!dumped.contains("password"));
    assert!(!dumped.contains("keyring"));
}
