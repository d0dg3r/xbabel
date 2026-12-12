//! The **Account** identity line on **Settings** never shows the raw **Account** id.
use super::*;
use xbabel_core::{AccountId, ContextKind, ProviderKind};
use xbabel_store::AccountConfig;

fn hub_with_bare_teams_account() -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("teams:org:7".into()),
            display_name: "Example AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    HubController::boot(config, Box::new(store)).expect("boot")
}

#[test]
fn account_card_without_a_known_identity_shows_no_account_id() {
    let hub = hub_with_bare_teams_account();
    let row = hub
        .settings_account_groups()
        .into_iter()
        .flat_map(|group| group.accounts)
        .next()
        .expect("teams row");
    assert_eq!(row.identity, "");
}

#[test]
fn detail_subtitle_without_a_known_identity_shows_only_the_provider_kind() {
    let mut hub = hub_with_bare_teams_account();
    hub.resolve_interface_language("de");
    hub.select_settings_account(AccountId("teams:org:7".into()));
    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(detail.subtitle(), "Microsoft Teams · Organisation");
}

#[test]
fn teams_sessions_row_without_a_known_identity_names_the_account() {
    let hub = hub_with_bare_teams_account();
    let label = hub.settings_teams_session_label(&AccountId("teams:org:7".into()), "Inaktiv");
    assert_eq!(label, "Example AG · Inaktiv");
}

#[test]
fn teams_sessions_row_with_a_known_identity_shows_it() {
    use xbabel_core::{CalendarSourceConfig, CalendarSourceKind};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("teams:org:7".into()),
            display_name: "Example AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        calendar_sources: vec![CalendarSourceConfig {
            id: "src-teams-7".into(),
            account_id: AccountId("teams:org:7".into()),
            kind: CalendarSourceKind::OutlookTeams,
            context: ContextKind::Work,
            name: "Example AG".into(),
            color_hex: "#60A5FA".into(),
            enabled: true,
            writable: true,
            url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
            username: Some("joe@example.com".into()),
        }],
        ..HubConfig::default()
    };
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    let label = hub.settings_teams_session_label(&AccountId("teams:org:7".into()), "Inaktiv");
    assert_eq!(label, "Example AG · joe@example.com · Inaktiv");
}

/// One **Account** per source kind, each with exactly one source of that kind.
fn hub_with_one_account_per_source_kind() -> HubController {
    use xbabel_core::{
        AddressBookSourceConfig, AddressBookSourceKind, CalendarSourceConfig, CalendarSourceKind,
        MailSourceConfig, MailSourceKind, MatrixAccountConfig, PluginAccountConfig,
        SipEndpointConfig, SipTransport, SlackAccountConfig, TalkAccountConfig,
    };
    let id = |name: &str| AccountId(format!("acct:{name}"));
    let config = HubConfig {
        calendar_sources: vec![CalendarSourceConfig {
            id: "cal-1".into(),
            account_id: id("cal"),
            kind: CalendarSourceKind::CalDav,
            context: ContextKind::Work,
            name: "Kalender".into(),
            color_hex: "#60A5FA".into(),
            enabled: true,
            writable: true,
            url: "https://dav.example.ch".into(),
            username: Some("joe".into()),
        }],
        mail_sources: vec![MailSourceConfig {
            id: "mail-1".into(),
            account_id: id("mail"),
            kind: MailSourceKind::Imap,
            context: ContextKind::Work,
            name: "Posteingang".into(),
            enabled: true,
            url: "imap.example.ch".into(),
            username: Some("joe@ch.example.com".into()),
            imap_port: Some(993),
            invitation_calendar_id: None,
            invitation_scan: None,
            smtp_host: None,
        }],
        address_book_sources: vec![AddressBookSourceConfig {
            id: "ab-1".into(),
            account_id: id("ab"),
            kind: AddressBookSourceKind::CardDav,
            context: ContextKind::Work,
            name: "Kontakte".into(),
            enabled: true,
            url: "https://contacts.example.ch".into(),
            username: None,
        }],
        sip_endpoints: vec![SipEndpointConfig {
            id: "sip-1".into(),
            account_id: id("sip"),
            context: ContextKind::Work,
            name: "Büro".into(),
            enabled: true,
            registrar: "sip.example.ch".into(),
            username: "4144".into(),
            transport: SipTransport::Udp,
            stun_url: None,
        }],
        matrix_accounts: vec![MatrixAccountConfig {
            id: "matrix-1".into(),
            account_id: id("matrix"),
            context: ContextKind::Work,
            name: "Matrix".into(),
            enabled: true,
            homeserver_url: "https://matrix.example.ch".into(),
            user_id: "@joe:example.ch".into(),
            device_id: "XBL09".into(),
        }],
        slack_accounts: vec![SlackAccountConfig {
            id: "slack-1".into(),
            account_id: id("slack"),
            context: ContextKind::Work,
            name: "Slack".into(),
            enabled: true,
            team_id: "T123".into(),
            team_name: "KMU-Hub".into(),
            user_id: "U123".into(),
        }],
        talk_accounts: vec![TalkAccountConfig {
            id: "talk-1".into(),
            account_id: id("talk"),
            context: ContextKind::Work,
            name: "Talk".into(),
            enabled: true,
            base_url: "https://cloud.example.ch".into(),
            username: "joe".into(),
        }],
        plugin_accounts: vec![PluginAccountConfig {
            id: "plugin-1".into(),
            account_id: id("plugin"),
            context: ContextKind::Work,
            name: "Plugin".into(),
            enabled: true,
            command: "/usr/bin/true".into(),
            args: Vec::new(),
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    HubController::boot(config, Box::new(store)).expect("boot")
}

#[test]
fn identity_line_and_card_error_find_the_same_source_for_every_source_kind() {
    let hub = hub_with_one_account_per_source_kind();
    // (account, identity line, the synced source id the card error belongs to)
    let cases = [
        ("acct:cal", "joe · https://dav.example.ch", Some("cal-1")),
        ("acct:mail", "joe@ch.example.com", Some("mail-1")),
        ("acct:ab", "https://contacts.example.ch", Some("ab-1")),
        ("acct:sip", "sip.example.ch · 4144", None),
        ("acct:matrix", "@joe:example.ch", None),
        ("acct:slack", "KMU-Hub · U123", None),
        ("acct:talk", "https://cloud.example.ch", None),
        ("acct:plugin", "/usr/bin/true", None),
    ];
    for (account, identity, _) in cases {
        let account_id = AccountId(account.into());
        assert_eq!(hub.identity_for_account(&account_id), identity, "{account}");
        for (owner, _, synced) in cases {
            let Some(source_id) = synced else { continue };
            assert_eq!(
                hub.account_owns_source(&account_id, source_id),
                owner == account,
                "{account} owns {source_id}"
            );
        }
    }
}
