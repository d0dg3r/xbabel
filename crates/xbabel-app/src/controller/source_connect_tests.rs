use super::*;
use xbabel_store::{AccountConfig, InMemorySecretStore, SqliteHubStore};

const ORG: &str = "teams:org:1";

fn teams_account(id: &str, provider: ProviderKind) -> AccountConfig {
    AccountConfig {
        id: AccountId(id.into()),
        display_name: "Example AG".into(),
        provider,
        context: ContextKind::Work,
    }
}

/// A Hub with one Teams Org **Account** in the Work **Context** and the in-memory keyring.
fn hub_with(accounts: Vec<AccountConfig>) -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    HubController::boot_with_secrets(
        HubConfig {
            accounts,
            ..HubConfig::default()
        },
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot")
}

fn org_hub() -> HubController {
    hub_with(vec![teams_account(ORG, ProviderKind::TeamsOrg)])
}

#[test]
fn a_teams_org_account_without_graph_mail_offers_outlook_mail() {
    let hub = org_hub();
    assert_eq!(
        hub.source_connect_offers(&AccountId(ORG.into())),
        vec![SourceConnectKind::OutlookMail]
    );
}

#[test]
fn a_teams_org_account_with_graph_mail_offers_nothing() {
    let mut hub = org_hub();
    hub.config.mail_sources.push(MailSourceConfig {
        id: "src-mail".into(),
        account_id: AccountId(ORG.into()),
        kind: MailSourceKind::GraphMail,
        context: ContextKind::Work,
        name: "Posteingang".into(),
        enabled: true,
        url: String::new(),
        username: None,
        imap_port: None,
    });
    assert_eq!(hub.source_connect_offers(&AccountId(ORG.into())), vec![]);
}

#[test]
fn a_teams_personal_account_offers_nothing() {
    let hub = hub_with(vec![teams_account(
        "teams:personal:1",
        ProviderKind::TeamsPersonal,
    )]);
    assert_eq!(
        hub.source_connect_offers(&AccountId("teams:personal:1".into())),
        vec![]
    );
}

/// The one **MailSource** of the Teams Org **Account**.
fn org_mail_source(hub: &HubController) -> MailSourceConfig {
    let sources: Vec<_> = hub
        .config()
        .mail_sources
        .iter()
        .filter(|source| source.account_id == AccountId(ORG.into()))
        .cloned()
        .collect();
    assert_eq!(sources.len(), 1, "one MailSource on the Account");
    sources[0].clone()
}

#[test]
fn connecting_outlook_mail_creates_a_switched_on_graph_mail_source_in_the_account_context() {
    let mut account = teams_account(ORG, ProviderKind::TeamsOrg);
    account.context = ContextKind::Personal;
    let mut hub = hub_with(vec![account]);
    hub.resolve_interface_language("de");

    hub.connect_account_source(&AccountId(ORG.into()), SourceConnectKind::OutlookMail)
        .expect("connect");

    let source = org_mail_source(&hub);
    assert_eq!(source.kind, MailSourceKind::GraphMail);
    assert!(source.enabled);
    assert_eq!(source.context, ContextKind::Personal);
    assert_eq!(source.name, "Outlook-Mail");
}

#[test]
fn english_names_the_connected_source_outlook_mail() {
    let mut hub = org_hub();
    hub.resolve_interface_language("en");

    hub.connect_account_source(&AccountId(ORG.into()), SourceConnectKind::OutlookMail)
        .expect("connect");

    assert_eq!(org_mail_source(&hub).name, "Outlook mail");
}

#[test]
fn connecting_outlook_mail_reads_the_teams_graph_secret_and_writes_none() {
    let mut hub = org_hub();
    let graph_key = xbabel_core::outlook_graph_secret_key(&AccountId(ORG.into()));

    hub.connect_account_source(&AccountId(ORG.into()), SourceConnectKind::OutlookMail)
        .expect("connect");

    let source = org_mail_source(&hub);
    assert_eq!(xbabel_mail::graph_mail_secret_key(&source.account_id), graph_key);
    assert_eq!(hub.secrets.writes_to(&graph_key), 0);
    assert_eq!(hub.secrets_mut().get_secret(&graph_key).expect("read"), None);
}
