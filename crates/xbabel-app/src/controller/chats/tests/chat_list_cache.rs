//! The cache forgets a **Conversation** the **Provider** no longer lists (ADR-0033).

use super::*;
use xbabel_store::HubStore;

fn personal_config(personal: &AccountId) -> HubConfig {
    HubConfig {
        accounts: vec![AccountConfig {
            id: personal.clone(),
            display_name: "Privat".into(),
            provider: ProviderKind::TeamsPersonal,
            context: ContextKind::Personal,
        }],
        ..HubConfig::default()
    }
}

fn cached_ids_after_reboot(path: &std::path::Path, config: HubConfig) -> Vec<String> {
    let store = SqliteHubStore::open(path).expect("reopen");
    let hub = HubController::boot(config, Box::new(store)).expect("reboot");
    hub.visible_conversations()
        .into_iter()
        .map(|chat| chat.id.clone())
        .collect()
}

#[test]
fn personal_snapshot_without_a_cached_conversation_drops_it_from_the_store() {
    let personal = AccountId("teams-personal".into());
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("hub.sqlite");
    {
        let mut store = SqliteHubStore::open(&path).expect("store");
        store
            .upsert_conversation(&direct_summary(
                &personal,
                "19:gone",
                ContextKind::Personal,
                0,
            ))
            .expect("seed");
        let mut hub =
            HubController::boot(personal_config(&personal), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(ListedConversations {
            account_id: personal.clone(),
            conversations: vec![direct_summary(
                &personal,
                "19:kept",
                ContextKind::Personal,
                0,
            )],
            image: None,
            latest_at: None,
        }));
        hub.refresh_live_inbox();
    }

    assert_eq!(
        cached_ids_after_reboot(&path, personal_config(&personal)),
        ["19:kept"]
    );
}

#[test]
fn org_list_without_a_cached_conversation_drops_it_from_the_store() {
    let org = AccountId("teams-org".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: org.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("hub.sqlite");
    {
        let mut store = SqliteHubStore::open(&path).expect("store");
        store
            .upsert_conversation(&direct_summary(&org, "19:gone", ContextKind::Work, 0))
            .expect("seed");
        let mut hub = HubController::boot(config.clone(), Box::new(store)).expect("boot");
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            org.clone(),
            vec![direct_summary(&org, "19:kept", ContextKind::Work, 0)],
        ));
        hub.refresh_live_inbox();
        hub.ask_conversation_list();
    }

    assert_eq!(cached_ids_after_reboot(&path, config), ["19:kept"]);
}
