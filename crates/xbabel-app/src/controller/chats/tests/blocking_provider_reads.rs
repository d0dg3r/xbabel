//! The **Hub** reads Slack, Matrix, Nextcloud Talk and plugin **Account**s from their wrapper
//! (ADR-0038): the tick never reaches their servers.

use super::blocking_fake::{BlockingFake, Calls, Gate, wait_for};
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

pub(super) fn slack() -> AccountId {
    AccountId("slack-1".into())
}

pub(super) fn hub_with_slack_account() -> HubController {
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: slack(),
            display_name: "Slack".into(),
            provider: ProviderKind::Slack,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    HubController::boot(config, Box::new(store)).expect("boot")
}

#[test]
fn a_wrapped_accounts_health_is_unknown_until_the_first_check_answers() {
    let mut hub = hub_with_slack_account();
    let gate = Gate::closed();
    hub.attach_blocking_chat_provider(Box::new(BlockingFake::new(
        &slack(),
        gate.clone(),
        Calls::default(),
    )));
    hub.refresh_live_inbox_at(12);
    gate.wait_for_held_call();
    assert_eq!(hub.chat_provider_health(&slack()), None);

    gate.release();
    let health = wait_for(|| {
        hub.refresh_stream(12);
        hub.chat_provider_health(&slack())
    });
    assert_eq!(health, Some(SessionHealth::Connected));
}

#[test]
fn ticks_read_a_wrapped_account_from_its_worker_and_show_loading_until_its_first_list() {
    let mut hub = hub_with_slack_account();
    let calls = Calls::default();
    let mut fake = BlockingFake::new(&slack(), Gate::open(), calls.clone());
    fake.rows = vec![direct_summary(&slack(), "D1", ContextKind::Work, 1)];
    hub.attach_blocking_chat_provider(Box::new(fake));

    for _ in 0..3 {
        hub.refresh_stream(12);
    }
    assert!(hub.visible_conversations().is_empty());
    assert_eq!(hub.older_chats_label(), Some("Chats werden geladen…"));

    hub.refresh_live_inbox_at(12);
    let rows = wait_for(|| {
        hub.refresh_stream(12);
        let rows = hub.visible_conversations();
        (!rows.is_empty()).then_some(rows.len())
    });
    assert_eq!(rows, Some(1));
    assert_eq!(hub.older_chats_label(), None);
    assert!(calls.none_on(std::thread::current().id()));
}

#[test]
fn a_wake_applies_a_finished_list_refresh_without_waiting_for_the_tick() {
    let mut hub = hub_with_slack_account();
    let mut fake = BlockingFake::new(&slack(), Gate::open(), Calls::default());
    fake.rows = vec![direct_summary(&slack(), "D1", ContextKind::Work, 1)];
    hub.attach_blocking_chat_provider(Box::new(fake));
    hub.refresh_stream(12);

    hub.refresh_live_inbox_at(12);
    let rows = wait_for(|| {
        hub.apply_live_teams_event(LiveTeamsEvent::ChatResultReady {
            account_id: slack(),
        });
        let rows = hub.visible_conversations();
        (!rows.is_empty()).then_some(rows.len())
    });
    assert_eq!(rows, Some(1));
}
