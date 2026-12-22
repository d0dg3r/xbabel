use super::*;
use xbabel_core::{AccountId, ContextKind};

fn hub() -> HubController {
    HubController::boot(
        HubConfig::default(),
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
    )
    .expect("boot")
}

/// `ids` holds every **Account** id and every id of the source list under test.
fn assert_unique(ids: Vec<String>) {
    let mut sorted = ids.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "duplicate id in {ids:?}");
}

fn account_ids(hub: &HubController) -> Vec<String> {
    hub.config()
        .accounts
        .iter()
        .map(|account| account.id.0.clone())
        .collect()
}

fn first_account(hub: &HubController) -> AccountId {
    hub.config().accounts[0].id.clone()
}

#[test]
fn a_mail_source_added_after_a_removal_gets_ids_nobody_holds() {
    let mut hub = hub();
    let add = |hub: &mut HubController| {
        hub.add_imap_mail_source(
            "Privat",
            "imap.example.com",
            "owner@example.com",
            "app-password",
            ContextKind::Personal,
            None,
        )
        .expect("mail source");
    };
    add(&mut hub);
    add(&mut hub);
    hub.remove_account(&first_account(&hub)).expect("remove");
    add(&mut hub);

    let mut ids = account_ids(&hub);
    ids.extend(hub.config().mail_sources.iter().map(|s| s.id.clone()));
    assert_unique(ids);
}

#[test]
fn an_address_book_source_added_after_a_removal_gets_ids_nobody_holds() {
    let mut hub = hub();
    let add = |hub: &mut HubController| {
        hub.add_carddav_address_book(
            "Kontakte",
            "https://dav.example.com/contacts/",
            "owner@example.com",
            "app-password",
            ContextKind::Personal,
        )
        .expect("address book");
    };
    add(&mut hub);
    add(&mut hub);
    hub.remove_account(&first_account(&hub)).expect("remove");
    add(&mut hub);

    let mut ids = account_ids(&hub);
    ids.extend(
        hub.config()
            .address_book_sources
            .iter()
            .map(|s| s.id.clone()),
    );
    assert_unique(ids);
}

#[test]
fn a_matrix_account_added_after_a_removal_gets_ids_nobody_holds() {
    let mut hub = hub();
    let add = |hub: &mut HubController| {
        hub.add_matrix_account(
            "Matrix",
            "https://matrix.example.com",
            "@owner:example.com",
            "DEV1",
            "syt_token",
            ContextKind::Work,
        )
        .expect("matrix account");
    };
    add(&mut hub);
    add(&mut hub);
    hub.remove_account(&first_account(&hub)).expect("remove");
    add(&mut hub);

    let mut ids = account_ids(&hub);
    ids.extend(hub.config().matrix_accounts.iter().map(|a| a.id.clone()));
    assert_unique(ids);
}

#[test]
fn a_slack_account_added_after_a_removal_gets_ids_nobody_holds() {
    let mut hub = hub();
    hub.add_slack_account(
        "Slack",
        "T01234567",
        "example-team",
        "U0ABCDEF",
        "xoxp-token",
        ContextKind::Work,
    )
    .expect("slack account");
    hub.add_slack_account(
        "Slack two",
        "T01234567",
        "example-team",
        "U0OTHER",
        "xoxp-token-two",
        ContextKind::Work,
    )
    .expect("second slack account");
    hub.remove_account(&first_account(&hub)).expect("remove");
    hub.add_slack_account(
        "Slack three",
        "T09999999",
        "other-team",
        "U0ABCDEF",
        "xoxp-token-three",
        ContextKind::Work,
    )
    .expect("slack account after removal");

    let mut ids = account_ids(&hub);
    ids.extend(hub.config().slack_accounts.iter().map(|a| a.id.clone()));
    assert_unique(ids);
}

#[test]
fn a_talk_account_added_after_a_removal_gets_ids_nobody_holds() {
    let mut hub = hub();
    let add = |hub: &mut HubController| {
        hub.add_talk_account(
            "Talk",
            "https://cloud.example.com",
            "owner",
            "app-password",
            ContextKind::Work,
        )
        .expect("talk account");
    };
    add(&mut hub);
    add(&mut hub);
    hub.remove_account(&first_account(&hub)).expect("remove");
    add(&mut hub);

    let mut ids = account_ids(&hub);
    ids.extend(hub.config().talk_accounts.iter().map(|a| a.id.clone()));
    assert_unique(ids);
}

#[test]
fn a_plugin_account_added_after_a_removal_gets_ids_nobody_holds() {
    use xbabel_plugin::FakePluginTransport;

    let mut hub = hub();
    let add = |hub: &mut HubController| {
        hub.add_plugin_account(
            "Bridge",
            "/opt/xbabel/plugins/fake-chat",
            &[],
            ContextKind::Work,
            Some(Box::new(FakePluginTransport::default())),
        )
        .expect("plugin account");
    };
    add(&mut hub);
    add(&mut hub);
    hub.remove_account(&first_account(&hub)).expect("remove");
    add(&mut hub);

    let mut ids = account_ids(&hub);
    ids.extend(hub.config().plugin_accounts.iter().map(|a| a.id.clone()));
    assert_unique(ids);
}

#[test]
fn a_sip_endpoint_added_after_a_removal_gets_ids_nobody_holds() {
    use xbabel_core::SipTransport;

    let mut hub = hub();
    let add = |hub: &mut HubController| {
        hub.add_sip_account(
            "Büro",
            "sip:pbx.example.com",
            "1001",
            "sip-password",
            ContextKind::Work,
            SipTransport::Udp,
        )
        .expect("sip endpoint");
    };
    add(&mut hub);
    add(&mut hub);
    hub.remove_account(&first_account(&hub)).expect("remove");
    add(&mut hub);

    let mut ids = account_ids(&hub);
    ids.extend(hub.config().sip_endpoints.iter().map(|ep| ep.id.clone()));
    assert_unique(ids);
}
