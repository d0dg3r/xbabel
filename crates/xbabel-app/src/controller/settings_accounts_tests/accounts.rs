use super::*;

#[test]
fn empty_hub_exposes_empty_settings_account_groups() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    assert!(hub.settings_account_groups().is_empty());
}

#[test]
fn settings_account_list_includes_orphan_calendar_sources() {
    use xbabel_core::{AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        calendar_sources: vec![CalendarSourceConfig {
            id: "src-ics-1".into(),
            account_id: AccountId("ics-orphan".into()),
            kind: CalendarSourceKind::IcsFeed,
            context: ContextKind::Personal,
            name: "Feiertage ZH".into(),
            color_hex: "#475569".into(),
            enabled: true,
            writable: false,
            url: "https://feiertage.ch/zh.ics".into(),
            username: None,
        }],
        ..HubConfig::default()
    };
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    let groups = hub.settings_account_groups();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].context, ContextKind::Personal);
    assert_eq!(groups[0].accounts.len(), 1);
    assert_eq!(
        groups[0].accounts[0].account_id,
        AccountId("ics-orphan".into())
    );
    assert_eq!(groups[0].accounts[0].title, "Feiertage ZH");
}

#[test]
fn settings_account_list_includes_orphan_mail_address_book_sip_and_chat() {
    use xbabel_core::{
        AccountId, AddressBookSourceConfig, AddressBookSourceKind, ContextKind, MailSourceConfig,
        MailSourceKind, MatrixAccountConfig, SipEndpointConfig, SipTransport, SlackAccountConfig,
    };

    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        mail_sources: vec![MailSourceConfig {
            id: "src-imap-1".into(),
            account_id: AccountId("imap-orphan".into()),
            kind: MailSourceKind::Imap,
            context: ContextKind::Work,
            name: "IMAP Postfach".into(),
            enabled: true,
            url: "imap.example.ch".into(),
            username: Some("joe".into()),
            imap_port: Some(993),
            invitation_calendar_id: None,
            invitation_scan: None,
            smtp_host: None,
        }],
        address_book_sources: vec![AddressBookSourceConfig {
            id: "src-carddav-1".into(),
            account_id: AccountId("carddav-orphan".into()),
            kind: AddressBookSourceKind::CardDav,
            context: ContextKind::Personal,
            name: "CardDAV Kontakte".into(),
            enabled: true,
            url: "https://contacts.example.ch".into(),
            username: Some("joe".into()),
        }],
        sip_endpoints: vec![SipEndpointConfig {
            id: "sip-ep-1".into(),
            account_id: AccountId("sip-orphan".into()),
            context: ContextKind::Work,
            name: "Büro SIP".into(),
            enabled: true,
            registrar: "sip.example.ch".into(),
            username: "4144".into(),
            transport: SipTransport::Udp,
            stun_url: None,
        }],
        matrix_accounts: vec![MatrixAccountConfig {
            id: "src-matrix-1".into(),
            account_id: AccountId("matrix-orphan".into()),
            context: ContextKind::Work,
            name: "Chaos & Ops".into(),
            enabled: true,
            homeserver_url: "https://matrix.org".into(),
            user_id: "@joe:matrix.org".into(),
            device_id: "XBL09".into(),
        }],
        slack_accounts: vec![SlackAccountConfig {
            id: "src-slack-1".into(),
            account_id: AccountId("slack-orphan".into()),
            context: ContextKind::Work,
            name: "KMU-Hub".into(),
            enabled: true,
            team_id: "T123".into(),
            team_name: "KMU-Hub".into(),
            user_id: "U123".into(),
        }],
        ..HubConfig::default()
    };
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    let groups = hub.settings_account_groups();
    let ids: Vec<_> = groups
        .iter()
        .flat_map(|group| group.accounts.iter().map(|a| a.account_id.0.as_str()))
        .collect();
    assert!(ids.contains(&"imap-orphan"));
    assert!(ids.contains(&"carddav-orphan"));
    assert!(ids.contains(&"sip-orphan"));
    assert!(ids.contains(&"matrix-orphan"));
    assert!(ids.contains(&"slack-orphan"));
}

#[test]
fn english_teams_org_row_carries_badge_kind_identity_status_and_capabilities() {
    use xbabel_core::{
        AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
    };
    use xbabel_store::AccountConfig;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("teams:org:1".into()),
            display_name: "Example AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        calendar_sources: vec![CalendarSourceConfig {
            id: "src-teams-1".into(),
            account_id: AccountId("teams:org:1".into()),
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
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    let row = hub
        .settings_account_groups()
        .into_iter()
        .flat_map(|group| group.accounts)
        .find(|row| row.account_id == AccountId("teams:org:1".into()))
        .expect("teams org row");
    assert_eq!(row.provider_badge_code, "TO");
    assert_eq!(row.provider_badge_accent_hex, "#3B49DF");
    assert_eq!(row.provider_kind_label, "Microsoft Teams · Org");
    assert_eq!(row.identity, "joe@example.com");
    assert_eq!(row.status, SettingsAccountStatus::Ok);
    assert_eq!(row.status_text, "Ready");
    assert_eq!(
        row.capability_tags,
        vec![
            "Chat".to_string(),
            "Channel".to_string(),
            "Call".to_string(),
            "Presence".to_string(),
            "Calendar".to_string(),
            "Mail".to_string(),
            "Meeting".to_string(),
        ]
    );
}

#[test]
fn settings_account_list_follows_the_settings_search_query() {
    use xbabel_core::{AccountId, ContextKind, ProviderKind};
    use xbabel_store::AccountConfig;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: AccountId("work".into()),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: AccountId("personal".into()),
                display_name: "Microsoft Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            },
        ],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.set_settings_search_query("privat");
    let groups = hub.settings_account_groups();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].context, ContextKind::Personal);
    assert_eq!(groups[0].accounts.len(), 1);
    assert_eq!(
        groups[0].accounts[0].account_id,
        AccountId("personal".into())
    );
}

#[test]
fn selecting_a_settings_account_exposes_its_detail_model() {
    use xbabel_core::{AccountId, ContextKind, ProviderKind};
    use xbabel_store::AccountConfig;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("teams:org:1".into()),
            display_name: "Example AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.open_settings_provider_catalog();
    assert!(hub.settings_account_detail().is_none());
    hub.select_settings_account(AccountId("teams:org:1".into()));
    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(detail.account_id, AccountId("teams:org:1".into()));
    assert_eq!(detail.title, "Example AG");
    assert_eq!(detail.context, ContextKind::Work);
    assert_eq!(detail.status, SettingsAccountStatus::Ok);
    assert_eq!(detail.status_text, "Ready");
    assert!(detail.capability_tags.contains(&"Chat".to_string()));
    assert_eq!(
        hub.selected_settings_account_id(),
        Some(&AccountId("teams:org:1".into()))
    );
}

#[test]
fn settings_account_detail_includes_a_security_session_line() {
    use xbabel_core::{AccountId, ContextKind, ProviderKind};
    use xbabel_store::AccountConfig;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("teams:org:1".into()),
            display_name: "Example AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_settings_account(AccountId("teams:org:1".into()));
    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(detail.security_session_line, hub.settings_teams_org_hint());
}

#[test]
fn settings_account_detail_lists_owned_calendar_sources_with_default_flags() {
    use xbabel_core::{
        AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
    };
    use xbabel_store::AccountConfig;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("teams:org:1".into()),
            display_name: "Example AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        calendar_sources: vec![
            CalendarSourceConfig {
                id: "src-main".into(),
                account_id: AccountId("teams:org:1".into()),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Kalender".into(),
                color_hex: "#60A5FA".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                username: Some("joe@example.com".into()),
            },
            CalendarSourceConfig {
                id: "src-ro".into(),
                account_id: AccountId("teams:org:1".into()),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Pikett".into(),
                color_hex: "#38BDF8".into(),
                enabled: false,
                writable: false,
                url: "https://graph.microsoft.com/v1.0/me/calendars/pikett".into(),
                username: Some("joe@example.com".into()),
            },
            CalendarSourceConfig {
                id: "src-other".into(),
                account_id: AccountId("other".into()),
                kind: CalendarSourceKind::IcsFeed,
                context: ContextKind::Personal,
                name: "Feiertage".into(),
                color_hex: "#475569".into(),
                enabled: true,
                writable: false,
                url: "https://feiertage.ch/zh.ics".into(),
                username: None,
            },
        ],
        work_default_calendar_id: Some("src-main".into()),
        personal_default_calendar_id: Some("src-other".into()),
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_settings_account(AccountId("teams:org:1".into()));
    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(detail.calendar_sources.len(), 2);
    assert_eq!(detail.calendar_sources[0].source_id, "src-main");
    assert_eq!(detail.calendar_sources[0].name, "Kalender");
    assert_eq!(detail.calendar_sources[0].color_hex, "#60A5FA");
    assert_eq!(detail.calendar_sources[0].access_label, "Writable");
    assert!(detail.calendar_sources[0].enabled);
    assert!(detail.calendar_sources[0].default_for_work);
    assert!(!detail.calendar_sources[0].default_for_personal);
    assert_eq!(detail.calendar_sources[1].source_id, "src-ro");
    assert_eq!(detail.calendar_sources[1].access_label, "Read only");
    assert!(!detail.calendar_sources[1].enabled);
    assert!(!detail.calendar_sources[1].default_for_work);
    assert!(!detail.calendar_sources[1].default_for_personal);
}

#[test]
fn teams_auth_failure_surfaces_on_account_error_banner() {
    use xbabel_core::{AccountId, ContextKind, ProviderKind, SessionHealth};
    use xbabel_store::AccountConfig;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("teams:org:1".into()),
            display_name: "Example AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    let raw = r#"{"error":"invalid_grant","error_description":"AADSTS70000"}"#;
    hub.teams_start_errors
        .insert(AccountId("teams:org:1".into()), raw.into());
    hub.observe_session_health(&AccountId("teams:org:1".into()), SessionHealth::NeedsSignIn);
    hub.select_settings_account(AccountId("teams:org:1".into()));
    let detail = hub.settings_account_detail().expect("detail");
    let banner = detail.error_banner.expect("error banner");
    assert!(!banner.contains('{'));
    assert!(!banner.contains("invalid_grant"));
    assert!(!banner.contains("AADSTS70000"));
    assert_eq!(banner, hub.settings_shown_message(raw));
}

#[test]
fn german_account_banner_asks_for_a_new_sign_in_instead_of_the_raw_token_error() {
    use xbabel_core::{AccountId, ContextKind, ProviderKind};
    use xbabel_store::AccountConfig;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("teams:org:1".into()),
            display_name: "Beispiel AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    hub.teams_start_errors.insert(
        AccountId("teams:org:1".into()),
        "no fresh token for https://graph.microsoft.com/User.Read".into(),
    );
    hub.select_settings_account(AccountId("teams:org:1".into()));
    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(
        detail.error_banner.as_deref(),
        Some("Teams braucht eine neue Anmeldung. Bereits geladene Chats bleiben sichtbar.")
    );
}

#[test]
fn settings_account_detail_error_banner_uses_shown_message_never_raw_json() {
    use xbabel_core::{
        AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
    };
    use xbabel_store::AccountConfig;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("icloud:1".into()),
            display_name: "iCloud Familie".into(),
            provider: ProviderKind::ExternalPlugin("caldav".into()),
            context: ContextKind::Personal,
        }],
        calendar_sources: vec![CalendarSourceConfig {
            id: "src-icloud".into(),
            account_id: AccountId("icloud:1".into()),
            kind: CalendarSourceKind::CalDav,
            context: ContextKind::Personal,
            name: "Familie".into(),
            color_hex: "#EAB308".into(),
            enabled: true,
            writable: true,
            url: "https://caldav.icloud.com/".into(),
            username: Some("joe@icloud.example.com".into()),
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    let raw = r#"{"error":"invalid_grant","error_description":"token revoked"}"#;
    hub.last_sync_errors = vec![SourceSyncError {
        source_id: "src-icloud".into(),
        source_name: "Familie".into(),
        message: raw.into(),
    }];
    hub.select_settings_account(AccountId("icloud:1".into()));
    let detail = hub.settings_account_detail().expect("detail");
    let banner = detail.error_banner.expect("error banner");
    assert!(!banner.contains('{'));
    assert!(!banner.contains("invalid_grant"));
    assert!(!banner.contains("error_description"));
    assert_eq!(banner, hub.settings_shown_message(raw));
    assert!(
        banner.to_lowercase().contains("cache")
            || banner.to_lowercase().contains("cached")
            || banner.contains("available")
    );
}

#[test]
fn settings_account_detail_exposes_provider_appropriate_actions() {
    use xbabel_core::{AccountId, ContextKind, ProviderKind};
    use xbabel_store::AccountConfig;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: AccountId("teams:org:1".into()),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: AccountId("slack:1".into()),
                display_name: "KMU-Hub".into(),
                provider: ProviderKind::Slack,
                context: ContextKind::Work,
            },
        ],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_settings_account(AccountId("teams:org:1".into()));
    let teams = hub.settings_account_detail().expect("teams detail");
    assert_eq!(
        teams.actions,
        vec![
            SettingsAccountAction::OpenTeamsWindow,
            SettingsAccountAction::HeadlessStart,
            SettingsAccountAction::ProbeSession,
            SettingsAccountAction::Stop,
            SettingsAccountAction::SyncNow,
            SettingsAccountAction::ToggleEnable,
            SettingsAccountAction::Remove,
        ]
    );
    hub.select_settings_account(AccountId("slack:1".into()));
    let slack = hub.settings_account_detail().expect("slack detail");
    assert_eq!(
        slack.actions,
        vec![
            SettingsAccountAction::SyncNow,
            SettingsAccountAction::ToggleEnable,
            SettingsAccountAction::Remove,
        ]
    );
}

#[test]
fn teams_account_live_status_reflects_observed_session_health() {
    use xbabel_core::{AccountId, ContextKind, ProviderKind, SessionHealth};
    use xbabel_store::AccountConfig;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("teams:org:1".into()),
            display_name: "Example AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.observe_session_health(&AccountId("teams:org:1".into()), SessionHealth::NeedsSignIn);
    hub.select_settings_account(AccountId("teams:org:1".into()));
    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(detail.status, SettingsAccountStatus::Warning);
    assert_eq!(detail.status_text, "Needs sign-in");
}

#[test]
fn settings_account_detail_exposes_toggle_enable_for_chat_account() {
    use xbabel_core::{AccountId, ContextKind, ProviderKind, SlackAccountConfig};
    use xbabel_store::AccountConfig;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("slack:1".into()),
            display_name: "KMU-Hub".into(),
            provider: ProviderKind::Slack,
            context: ContextKind::Work,
        }],
        slack_accounts: vec![SlackAccountConfig {
            id: "src-slack-1".into(),
            account_id: AccountId("slack:1".into()),
            context: ContextKind::Work,
            name: "KMU-Hub".into(),
            enabled: true,
            team_id: "T123".into(),
            team_name: "KMU-Hub".into(),
            user_id: "U123".into(),
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_settings_account(AccountId("slack:1".into()));
    let detail = hub.settings_account_detail().expect("detail");
    assert!(detail.enabled);
    assert!(
        detail
            .actions
            .contains(&SettingsAccountAction::ToggleEnable)
    );
    hub.set_settings_account_enabled(&AccountId("slack:1".into()), false)
        .expect("disable");
    let detail = hub.settings_account_detail().expect("detail");
    assert!(!detail.enabled);
    assert!(!hub.config.slack_accounts[0].enabled);
}

#[test]
fn settings_account_detail_lists_owned_mail_and_address_book_sources() {
    use xbabel_core::{
        AccountId, AddressBookSourceConfig, AddressBookSourceKind, ContextKind, MailSourceConfig,
        MailSourceKind, ProviderKind,
    };
    use xbabel_store::AccountConfig;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("google:1".into()),
            display_name: "Google Workspace".into(),
            provider: ProviderKind::ExternalPlugin("google-calendar".into()),
            context: ContextKind::Personal,
        }],
        mail_sources: vec![
            MailSourceConfig {
                id: "src-mail-1".into(),
                account_id: AccountId("google:1".into()),
                kind: MailSourceKind::Gmail,
                context: ContextKind::Personal,
                name: "Gmail".into(),
                enabled: true,
                url: "https://gmail.googleapis.com/".into(),
                username: Some("joe@gmail.example.com".into()),
                imap_port: None,
                invitation_calendar_id: None,
                invitation_scan: None,
                smtp_host: None,
            },
            MailSourceConfig {
                id: "src-mail-other".into(),
                account_id: AccountId("other".into()),
                kind: MailSourceKind::Imap,
                context: ContextKind::Work,
                name: "Other mailbox".into(),
                enabled: true,
                url: "imap.example.ch".into(),
                username: Some("other".into()),
                imap_port: Some(993),
                invitation_calendar_id: None,
                invitation_scan: None,
                smtp_host: None,
            },
        ],
        address_book_sources: vec![AddressBookSourceConfig {
            id: "src-ab-1".into(),
            account_id: AccountId("google:1".into()),
            kind: AddressBookSourceKind::GooglePeople,
            context: ContextKind::Personal,
            name: "People".into(),
            enabled: false,
            url: "https://people.googleapis.com/".into(),
            username: Some("joe@gmail.example.com".into()),
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");
    hub.select_settings_account(AccountId("google:1".into()));
    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(detail.mail_sources.len(), 1);
    assert_eq!(detail.mail_sources[0].source_id, "src-mail-1");
    assert_eq!(detail.mail_sources[0].name, "Gmail");
    assert!(detail.mail_sources[0].enabled);
    assert_eq!(detail.address_book_sources.len(), 1);
    assert_eq!(detail.address_book_sources[0].source_id, "src-ab-1");
    assert_eq!(detail.address_book_sources[0].name, "People");
    assert!(!detail.address_book_sources[0].enabled);
}

#[test]
fn disconnecting_stops_the_teams_session_and_clears_its_default_calendar() {
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use xbabel_core::{ChromiumProfileLock, RecordingProcessSpawner};
    use xbabel_teams::TeamsAccountKind;
    use xbabel_teams::session::{TeamsLaunchMode, TeamsSessionManager};

    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let removed = hub
        .add_teams_account("Example AG", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let kept = hub
        .add_teams_account(
            "Example Verein",
            TeamsAccountKind::Org,
            ContextKind::Personal,
        )
        .expect("org in the personal context");
    let kept_source = hub
        .config()
        .calendar_sources
        .iter()
        .find(|source| source.account_id == kept.account_id)
        .map(|source| source.id.clone())
        .expect("personal calendar");
    hub.set_context_default_calendar(ContextKind::Work, Some("src-teams-1".into()))
        .expect("work default");
    hub.set_context_default_calendar(ContextKind::Personal, Some(kept_source.clone()))
        .expect("personal default");
    let profiles = tempfile::tempdir().expect("profiles");
    hub.attach_teams_runtime(TeamsSessionManager::with_runtime(
        profiles.path().to_path_buf(),
        Arc::new(Mutex::new(ChromiumProfileLock::default())),
        Box::new(spawn),
        Duration::ZERO,
    ));
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();
    assert_eq!(
        hub.teams_runtime().launch_mode(&removed.account_id),
        Some(TeamsLaunchMode::Headless)
    );
    assert_eq!(
        hub.teams_runtime().launch_mode(&kept.account_id),
        Some(TeamsLaunchMode::Headless)
    );

    hub.arm_settings_account_removal(&removed.account_id)
        .expect("arm");
    hub.commit_settings_account_removal().expect("disconnect");

    assert_eq!(hub.teams_runtime().launch_mode(&removed.account_id), None);
    assert!(
        hub.teams_session_specs()
            .iter()
            .all(|spec| spec.account_id != removed.account_id)
    );
    assert_eq!(
        hub.teams_runtime().launch_mode(&kept.account_id),
        Some(TeamsLaunchMode::Headless)
    );
    assert_eq!(hub.config().work_default_calendar_id, None);
    assert_eq!(
        hub.config().personal_default_calendar_id.as_deref(),
        Some(kept_source.as_str())
    );
}

#[test]
fn disconnecting_keeps_teams_token_cookie_and_client_secret_off_plain_storage() {
    use xbabel_calendar::google::{GoogleCalendarInfo, GoogleOAuthSecret};
    use xbabel_teams::TeamsAccountKind;

    struct DiagnosticsGuard;
    impl Drop for DiagnosticsGuard {
        fn drop(&mut self) {
            xbabel_core::diagnostics::clear_installed_for_test();
        }
    }

    let token = "eyJhbGciOi-teams-access-token";
    let cookie = "ESTSAUTH=teams-session-cookie";
    let client_secret = "google-client-secret-value";

    let dir = tempfile::tempdir().expect("tempdir");
    xbabel_core::diagnostics::clear_installed_for_test();
    let _guard = DiagnosticsGuard;
    xbabel_core::diagnostics::install_in(dir.path());

    let config_path = dir.path().join("config.toml");
    let sqlite_path = dir.path().join("hub.sqlite");
    let store = SqliteHubStore::open(&sqlite_path).expect("sqlite");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        Some(config_path.clone()),
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    let teams = hub
        .add_teams_account("Example AG", TeamsAccountKind::Org, ContextKind::Work)
        .expect("teams");
    hub.secrets_mut()
        .set_secret(
            &xbabel_core::outlook_graph_secret_key(&teams.account_id),
            token,
        )
        .expect("graph token");
    let google = hub
        .add_google_calendar_sources(
            "Google Work".into(),
            Some("joe@work.example".into()),
            ContextKind::Work,
            &GoogleOAuthSecret {
                client_id: "gcal-client-id".into(),
                client_secret: Some(client_secret.into()),
                refresh_token: "1//original-refresh".into(),
                token_endpoint: None,
                granted_at_epoch_secs: None,
                scopes: Vec::new(),
            },
            "https://www.googleapis.com/calendar/v3",
            vec![GoogleCalendarInfo {
                id: "primary".into(),
                summary: "Arbeit".into(),
                primary: true,
                writable: true,
                background_color: Some("#4285F4".into()),
            }],
        )
        .expect("google");
    let google_id = google[0].account_id.clone();

    hub.arm_settings_account_removal(&teams.account_id)
        .expect("arm teams");
    hub.commit_settings_account_removal()
        .expect("disconnect teams");
    hub.arm_settings_account_removal(&google_id)
        .expect("arm google");
    hub.commit_settings_account_removal()
        .expect("disconnect google");

    let config_text = std::fs::read_to_string(&config_path).expect("config.toml");
    let sqlite_bytes = std::fs::read(&sqlite_path).expect("sqlite bytes");
    let sqlite_text = String::from_utf8_lossy(&sqlite_bytes);
    let log_path = dir.path().join("diagnostics.log");
    let log_text = std::fs::read_to_string(&log_path).unwrap_or_default();
    for secret in [token, cookie, client_secret] {
        assert!(!config_text.contains(secret), "{secret}");
        assert!(!sqlite_text.contains(secret), "{secret}");
        assert!(!log_text.contains(secret), "{secret}");
    }
}

#[test]
fn switching_off_the_current_default_clears_it_and_selects_no_other() {
    use xbabel_core::{
        AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
    };
    use xbabel_store::AccountConfig;

    let account_id = AccountId("teams:org:1".into());
    let default_id = "src-default";
    let other_id = "src-other";
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: account_id.clone(),
            display_name: "Example AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        calendar_sources: vec![
            CalendarSourceConfig {
                id: default_id.into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Kalender".into(),
                color_hex: "#60A5FA".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                username: None,
            },
            CalendarSourceConfig {
                id: other_id.into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Pikett".into(),
                color_hex: "#38BDF8".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendars/pikett".into(),
                username: None,
            },
        ],
        work_default_calendar_id: Some(default_id.into()),
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(
        config,
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
    )
    .expect("boot");

    hub.toggle_calendar_source(default_id, false)
        .expect("switch off");

    assert!(hub.config().work_default_calendar_id.is_none());
    assert_eq!(
        hub.config()
            .calendar_sources
            .iter()
            .find(|source| source.id == other_id)
            .map(|source| source.enabled),
        Some(true)
    );
}

#[test]
fn setting_the_default_leaves_an_armed_source_question_armed() {
    use xbabel_core::{
        AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
    };
    use xbabel_store::AccountConfig;

    let account_id = AccountId("teams:org:1".into());
    let armed_id = "src-armed";
    let default_id = "src-default";
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: account_id.clone(),
            display_name: "Example AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        calendar_sources: vec![
            CalendarSourceConfig {
                id: armed_id.into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Kalender".into(),
                color_hex: "#60A5FA".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                username: None,
            },
            CalendarSourceConfig {
                id: default_id.into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Pikett".into(),
                color_hex: "#38BDF8".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendars/pikett".into(),
                username: None,
            },
        ],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(
        config,
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
    )
    .expect("boot");
    hub.arm_settings_source_removal(armed_id).expect("armed");

    hub.set_context_default_calendar(ContextKind::Work, Some(default_id.into()))
        .expect("set default");

    let question = hub.settings_source_removal_question().expect("still armed");
    assert_eq!(question.source_id, armed_id);
    assert_eq!(
        hub.config().work_default_calendar_id.as_deref(),
        Some(default_id)
    );
}

#[test]
fn work_default_calendar_choices_exclude_personal_and_ineligible_sources() {
    use xbabel_core::{
        AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
    };
    use xbabel_store::AccountConfig;

    let work_id = AccountId("teams:org:1".into());
    let personal_id = AccountId("teams:personal:1".into());
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: work_id.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: personal_id.clone(),
                display_name: "Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            },
        ],
        calendar_sources: vec![
            CalendarSourceConfig {
                id: "src-work".into(),
                account_id: work_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Arbeit".into(),
                color_hex: "#60A5FA".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                username: None,
            },
            CalendarSourceConfig {
                id: "src-off".into(),
                account_id: work_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Aus".into(),
                color_hex: "#38BDF8".into(),
                enabled: false,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendars/off".into(),
                username: None,
            },
            CalendarSourceConfig {
                id: "src-ro".into(),
                account_id: work_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Nur lesen".into(),
                color_hex: "#F59E0B".into(),
                enabled: true,
                writable: false,
                url: "https://graph.microsoft.com/v1.0/me/calendars/ro".into(),
                username: None,
            },
            CalendarSourceConfig {
                id: "src-personal".into(),
                account_id: personal_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Personal,
                name: "Privat".into(),
                color_hex: "#A78BFA".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                username: None,
            },
        ],
        ..HubConfig::default()
    };
    let hub = HubController::boot(
        config,
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
    )
    .expect("boot");

    let work_ids: Vec<_> = hub
        .settings_eligible_default_calendars(ContextKind::Work)
        .into_iter()
        .map(|source| source.source_id)
        .collect();
    assert_eq!(work_ids, vec!["src-work".to_string()]);

    let personal_ids: Vec<_> = hub
        .settings_eligible_default_calendars(ContextKind::Personal)
        .into_iter()
        .map(|source| source.source_id)
        .collect();
    assert_eq!(personal_ids, vec!["src-personal".to_string()]);
}
