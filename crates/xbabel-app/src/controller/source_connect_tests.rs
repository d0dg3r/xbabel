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
        invitation_calendar_id: None,
        invitation_scan: None,
        smtp_host: None,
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
    assert_eq!(
        xbabel_mail::graph_mail_secret_key(&source.account_id),
        graph_key
    );
    assert_eq!(hub.secrets.writes_to(&graph_key), 0);
    assert_eq!(
        hub.secrets_mut().get_secret(&graph_key).expect("read"),
        None
    );
}

/// 2024-01-15 12:01 UTC, one minute after the mail the fake Graph mailbox holds.
const NOW: i64 = 1_705_320_060;

/// A one-shot Graph mailbox on localhost that answers with one mail from Ada.
fn fake_graph_mailbox() -> String {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    let body = serde_json::json!({
        "value": [{
            "id": "m1",
            "subject": "Engine",
            "bodyPreview": "Notes",
            "receivedDateTime": "2024-01-15T12:00:00Z",
            "from": { "emailAddress": { "address": "ada@example.com" } },
            "toRecipients": [{ "emailAddress": { "address": "joe@example.com" } }],
            "ccRecipients": []
        }]
    })
    .to_string();
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut buf = [0u8; 8192];
        let _ = stream.read(&mut buf);
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(response.as_bytes());
    });
    format!("http://{addr}")
}

fn ada_in_the_address_book(hub: &mut HubController) {
    hub.person_mail_index_mut()
        .ingest_address_book(vec![xbabel_core::AddressBookEntry {
            source_id: "ab".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@example.com".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        }]);
}

#[test]
fn connected_outlook_mail_reaches_the_person_sheet_before_the_next_sync() {
    let mut hub = org_hub();
    let graph_key = xbabel_core::outlook_graph_secret_key(&AccountId(ORG.into()));
    hub.secrets_mut()
        .set_secret(&graph_key, "tok")
        .expect("token");
    ada_in_the_address_book(&mut hub);
    hub.connect_account_source(&AccountId(ORG.into()), SourceConnectKind::OutlookMail)
        .expect("connect");

    let mut start = hub.take_source_fetch(NOW).expect("fetch due");
    start.mail_sources[0].url = fake_graph_mailbox();
    let fetched = xbabel_mail::fetch_person_mail(
        &start.address_book_sources,
        &start.mail_sources,
        hub.secrets_mut(),
        start.now_epoch_secs,
        None,
        None,
    );
    hub.apply_source_fetch(fetched);

    hub.open_person_sheet_for_participant("Ada", Some("ada@example.com"), NOW);
    let ids: Vec<_> = hub
        .person_sheet()
        .expect("sheet")
        .messages
        .iter()
        .map(|message| message.id.clone())
        .collect();
    assert_eq!(ids, vec!["m1".to_string()]);
}

/// Connects Outlook mail without a Teams Graph token and lands its first fetch.
fn connected_outlook_mail_without_a_token(language: &str) -> (HubController, String) {
    let mut hub = org_hub();
    hub.resolve_interface_language(language);
    let source_id = hub
        .connect_account_source(&AccountId(ORG.into()), SourceConnectKind::OutlookMail)
        .expect("connect")
        .expect("offered");
    let start = hub.take_source_fetch(NOW).expect("fetch due");
    let fetched = xbabel_mail::fetch_person_mail(
        &start.address_book_sources,
        &start.mail_sources,
        hub.secrets_mut(),
        start.now_epoch_secs,
        None,
        None,
    );
    hub.apply_source_fetch(fetched);
    (hub, source_id)
}

#[test]
fn outlook_mail_without_a_teams_graph_token_shows_teams_session_needed() {
    let (hub, source_id) = connected_outlook_mail_without_a_token("de");
    assert_eq!(
        hub.settings_mail_source_status(&source_id).as_deref(),
        Some("Teams-Sitzung nötig")
    );
}

#[test]
fn english_outlook_mail_without_a_teams_graph_token_shows_teams_session_needed() {
    let (hub, source_id) = connected_outlook_mail_without_a_token("en");
    assert_eq!(
        hub.settings_mail_source_status(&source_id).as_deref(),
        Some("Teams session needed")
    );
}

#[test]
fn the_outlook_mail_control_reads_mail_verbinden_and_connect_mail() {
    let mut hub = org_hub();
    hub.resolve_interface_language("de");
    assert_eq!(
        hub.settings_source_connect_label(SourceConnectKind::OutlookMail),
        "Mail verbinden"
    );
    hub.resolve_interface_language("en");
    assert_eq!(
        hub.settings_source_connect_label(SourceConnectKind::OutlookMail),
        "Connect mail"
    );
}

#[test]
fn ui_settings_draws_mail_verbinden_and_hands_the_connect_to_the_hub() {
    let accounts = include_str!("../ui_settings/accounts.rs");
    let connect = include_str!("../ui_settings/source_connect.rs");
    let main = include_str!("../main.rs");
    assert!(accounts.contains("self.render_source_connect_offers("));
    assert!(accounts.contains("self.hub.settings_mail_source_status(&source.source_id)"));
    for call in [
        "self.hub.source_connect_offers(account_id)",
        "self.hub.settings_source_connect_label(kind)",
        "this.connect_account_source(&account_id, kind, cx)",
        "self.hub.take_source_fetch(",
        "view.hub.apply_source_fetch(fetched)",
    ] {
        assert!(
            connect.contains(call),
            "ui_settings/source_connect.rs does not call {call}"
        );
    }
    assert!(connect.contains("self.hub.connect_account_source(account_id, kind)"));
    assert!(connect.contains("self.start_source_fetch(cx)"));
    assert!(
        !main.contains("fn connect_account_source("),
        "main.rs is frozen: the connect lives in ui_settings/source_connect.rs"
    );
}

#[test]
fn the_first_fetch_of_a_connected_source_refreshes_the_teams_graph_tokens_like_the_sync() {
    let connect = include_str!("../ui_settings/source_connect.rs");
    let fetch = connect
        .split("fn start_source_fetch(")
        .nth(1)
        .expect("start_source_fetch");
    let refresh = fetch
        .find("self.hub.refresh_teams_graph_tokens();")
        .expect("start_source_fetch refreshes the Teams Graph tokens");
    let fetched = fetch
        .find("xbabel_mail::fetch_person_mail(")
        .expect("start_source_fetch fetches");
    assert!(refresh < fetched, "the refresh comes before the fetch");
}
