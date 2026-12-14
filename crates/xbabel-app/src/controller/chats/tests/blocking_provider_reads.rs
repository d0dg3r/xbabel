//! The **Hub** reads Slack, Matrix, Nextcloud Talk and plugin **Account**s from their wrapper
//! (ADR-0038): the tick never reaches their servers.

use super::*;
use xbabel_core::SessionHealth;
use xbabel_store::InMemorySecretStore;

fn hub_with_secrets() -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot")
}

#[test]
fn slack_matrix_talk_and_plugin_accounts_attach_behind_the_worker() {
    let mut hub = hub_with_secrets();
    hub.add_slack_account("Slack", "T1", "team", "U1", "xoxp-1", ContextKind::Work)
        .expect("slack");
    hub.add_matrix_account(
        "Matrix",
        "http://127.0.0.1:9",
        "@joe:example.test",
        "DEV1",
        "syt_1",
        ContextKind::Work,
    )
    .expect("matrix");
    hub.add_talk_account("Talk", "http://127.0.0.1:9", "joe", "pw", ContextKind::Work)
        .expect("talk");
    let mut transport = xbabel_plugin::FakePluginTransport::default();
    transport.script(
        "session.health",
        Ok(serde_json::json!({ "status": "connected" })),
    );
    hub.add_plugin_account(
        "Bridge",
        "/opt/xbabel/plugins/fake-chat",
        &[],
        ContextKind::Work,
        Some(Box::new(transport)),
    )
    .expect("plugin");

    for account in ["slack-1", "matrix-1", "talk-1", "plugin-1"] {
        let account_id = AccountId(account.into());
        assert!(hub.has_chat_provider(&account_id), "{account} attached");
        assert_eq!(
            hub.chat_provider_health(&account_id),
            None,
            "{account} health is unknown until the worker's first check"
        );
    }
}

#[test]
fn teams_accounts_answer_health_without_a_worker() {
    let mut hub = hub_with_secrets();
    let org = AccountId("teams-org".into());
    hub.attach_org_library_chat(TeamsOrgLibraryChat::awaiting_listings(org.clone()));

    assert!(hub.chat_provider_health(&org).is_some());
}
