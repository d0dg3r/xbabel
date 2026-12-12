use super::*;

#[test]
fn reauthentication_is_offered_for_a_keyring_secret_and_an_oauth_grant() {
    use xbabel_calendar::caldav::DiscoveredCalendar;
    use xbabel_calendar::google::{GoogleCalendarInfo, GoogleOAuthSecret};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let added = hub
        .add_caldav_sources(
            "iCloud",
            "joe@icloud.example.com",
            "old-app-password",
            ContextKind::Personal,
            vec![DiscoveredCalendar {
                name: "Familie".into(),
                url: "https://caldav.icloud.com/123/calendars/family/".into(),
                color_hex: "#F5C542".into(),
                writable: true,
            }],
        )
        .expect("caldav");
    let caldav_id = hub
        .config()
        .calendar_sources
        .iter()
        .find(|source| source.id == added[0])
        .expect("caldav source")
        .account_id
        .clone();
    hub.add_google_calendar_sources(
        "Google Work".into(),
        Some("joe@work.example".into()),
        ContextKind::Work,
        &GoogleOAuthSecret {
            client_id: "gcal-client-id".into(),
            client_secret: Some("google-client-secret-value".into()),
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
    let google_id = hub
        .config()
        .accounts
        .iter()
        .find(|account| account.display_name == "Google Work")
        .expect("google account")
        .id
        .clone();

    hub.select_settings_account(caldav_id.clone());
    let caldav = hub.settings_account_detail().expect("caldav detail");
    assert!(caldav.actions.contains(&SettingsAccountAction::SignInAgain));
    assert_eq!(
        hub.settings_account_action_label(SettingsAccountAction::SignInAgain),
        "Erneut anmelden"
    );
    let form = hub
        .settings_account_reauthentication_form(&caldav_id)
        .expect("caldav form");
    assert_eq!(
        form.identity,
        "joe@icloud.example.com · https://caldav.icloud.com/123/calendars/family/"
    );

    hub.resolve_interface_language("en");
    hub.select_settings_account(google_id.clone());
    let google = hub.settings_account_detail().expect("google detail");
    assert!(google.actions.contains(&SettingsAccountAction::SignInAgain));
    assert_eq!(
        hub.settings_account_action_label(SettingsAccountAction::SignInAgain),
        "Sign in again"
    );
    let form = hub
        .settings_account_reauthentication_form(&google_id)
        .expect("google form");
    assert_eq!(form.identity, "joe@work.example");
}

#[test]
fn committing_reauthentication_keeps_the_account_and_replaces_the_secret() {
    use xbabel_calendar::caldav::DiscoveredCalendar;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let added = hub
        .add_caldav_sources(
            "iCloud",
            "joe@icloud.example.com",
            "old-app-password",
            ContextKind::Personal,
            vec![DiscoveredCalendar {
                name: "Familie".into(),
                url: "https://caldav.icloud.com/123/calendars/family/".into(),
                color_hex: "#F5C542".into(),
                writable: true,
            }],
        )
        .expect("caldav");
    let account_id = hub
        .config()
        .calendar_sources
        .iter()
        .find(|source| source.id == added[0])
        .expect("caldav source")
        .account_id
        .clone();
    hub.select_settings_account(account_id.clone());
    hub.commit_settings_account_reauthentication(&account_id, "new-app-password")
        .expect("replace secret");

    assert_eq!(hub.config().accounts.len(), 1);
    assert_eq!(hub.config().accounts[0].id, account_id);
    assert_eq!(
        hub.config().calendar_sources[0].username.as_deref(),
        Some("joe@icloud.example.com")
    );
    assert_eq!(
        hub.config().calendar_sources[0].url,
        "https://caldav.icloud.com/123/calendars/family/"
    );
    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(detail.account_id, account_id);
    assert_eq!(
        detail.identity,
        "joe@icloud.example.com · https://caldav.icloud.com/123/calendars/family/"
    );
    let stored = hub
        .secrets()
        .get_secret(&caldav_secret_key(&account_id))
        .expect("secret read")
        .expect("secret present");
    assert_eq!(stored, "new-app-password");
}

#[test]
fn reauthentication_replaces_only_that_accounts_secret() {
    use xbabel_calendar::google::GoogleOAuthSecret;
    use xbabel_core::{
        AccountId, AddressBookSourceConfig, AddressBookSourceKind, CalendarSourceConfig,
        CalendarSourceKind, ContextKind, MailSourceConfig, MailSourceKind, MatrixAccountConfig,
        ProviderKind, SipEndpointConfig, SipTransport, SlackAccountConfig, TalkAccountConfig,
    };
    use xbabel_store::AccountConfig;

    let account_id = AccountId("google-1".into());
    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: account_id.clone(),
            display_name: "Google Work".into(),
            provider: ProviderKind::ExternalPlugin("google-calendar".into()),
            context: ContextKind::Work,
        }],
        calendar_sources: vec![CalendarSourceConfig {
            id: "cal-google".into(),
            account_id: account_id.clone(),
            kind: CalendarSourceKind::GoogleCalendar,
            context: ContextKind::Work,
            name: "Arbeit".into(),
            color_hex: "#4285F4".into(),
            enabled: true,
            writable: true,
            url: "https://www.googleapis.com/calendar/v3/calendars/primary".into(),
            username: Some("joe@work.example".into()),
        }],
        mail_sources: vec![MailSourceConfig {
            id: "mail-1".into(),
            account_id: account_id.clone(),
            kind: MailSourceKind::Imap,
            context: ContextKind::Work,
            name: "Posteingang".into(),
            enabled: true,
            url: "imap.example.ch".into(),
            username: Some("joe@work.example".into()),
            imap_port: Some(993),
            invitation_calendar_id: None,
            invitation_scan: None,
            smtp_host: None,
        }],
        address_book_sources: vec![AddressBookSourceConfig {
            id: "ab-1".into(),
            account_id: account_id.clone(),
            kind: AddressBookSourceKind::CardDav,
            context: ContextKind::Work,
            name: "Kontakte".into(),
            enabled: true,
            url: "https://carddav.example.ch".into(),
            username: Some("joe@work.example".into()),
        }],
        sip_endpoints: vec![SipEndpointConfig {
            id: "sip-1".into(),
            account_id: account_id.clone(),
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
            account_id: account_id.clone(),
            context: ContextKind::Work,
            name: "Matrix".into(),
            enabled: true,
            homeserver_url: "https://matrix.example.ch".into(),
            user_id: "@joe:example.ch".into(),
            device_id: "XBL09".into(),
        }],
        slack_accounts: vec![SlackAccountConfig {
            id: "slack-1".into(),
            account_id: account_id.clone(),
            context: ContextKind::Work,
            name: "Slack".into(),
            enabled: true,
            team_id: "T123".into(),
            team_name: "KMU-Hub".into(),
            user_id: "U123".into(),
        }],
        talk_accounts: vec![TalkAccountConfig {
            id: "talk-1".into(),
            account_id: account_id.clone(),
            context: ContextKind::Work,
            name: "Talk".into(),
            enabled: true,
            base_url: "https://cloud.example.ch".into(),
            username: "joe".into(),
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let original = GoogleOAuthSecret {
        client_id: "gcal-client-id".into(),
        client_secret: Some("google-client-secret-value".into()),
        refresh_token: "1//original-refresh".into(),
        token_endpoint: None,
        granted_at_epoch_secs: None,
        scopes: Vec::new(),
    };
    hub.secrets_mut()
        .set_secret(
            &google_secret_key(&account_id),
            &serde_json::to_string(&original).expect("grant json"),
        )
        .expect("google secret");
    for (key, value) in [
        (caldav_secret_key(&account_id), "caldav-password-stays"),
        (
            imap_secret_key(&account_id, "mail-1"),
            "imap-password-stays",
        ),
        (
            carddav_secret_key(&account_id, "ab-1"),
            "carddav-password-stays",
        ),
        (sip_secret_key(&account_id, "sip-1"), "sip-password-stays"),
        (
            matrix_secret_key(&account_id, "matrix-1"),
            "matrix-secret-stays",
        ),
        (
            slack_secret_key(&account_id, "slack-1"),
            "slack-secret-stays",
        ),
        (talk_secret_key(&account_id, "talk-1"), "talk-secret-stays"),
    ] {
        hub.secrets_mut()
            .set_secret(&key, value)
            .expect("other secret");
    }

    hub.commit_settings_account_reauthentication(&account_id, "1//replacement-refresh")
        .expect("replace grant");

    let stored: GoogleOAuthSecret = serde_json::from_str(
        &hub.secrets()
            .get_secret(&google_secret_key(&account_id))
            .expect("google read")
            .expect("google present"),
    )
    .expect("grant still json");
    assert_eq!(stored.client_id, "gcal-client-id");
    assert_eq!(
        stored.client_secret.as_deref(),
        Some("google-client-secret-value")
    );
    assert_eq!(stored.refresh_token, "1//replacement-refresh");
    assert_eq!(
        hub.secrets()
            .get_secret(&caldav_secret_key(&account_id))
            .expect("caldav read")
            .as_deref(),
        Some("caldav-password-stays")
    );
    assert_eq!(
        hub.secrets()
            .get_secret(&imap_secret_key(&account_id, "mail-1"))
            .expect("imap read")
            .as_deref(),
        Some("imap-password-stays")
    );
    assert_eq!(
        hub.secrets()
            .get_secret(&carddav_secret_key(&account_id, "ab-1"))
            .expect("carddav read")
            .as_deref(),
        Some("carddav-password-stays")
    );
    assert_eq!(
        hub.secrets()
            .get_secret(&sip_secret_key(&account_id, "sip-1"))
            .expect("sip read")
            .as_deref(),
        Some("sip-password-stays")
    );
    assert_eq!(
        hub.secrets()
            .get_secret(&matrix_secret_key(&account_id, "matrix-1"))
            .expect("matrix read")
            .as_deref(),
        Some("matrix-secret-stays")
    );
    assert_eq!(
        hub.secrets()
            .get_secret(&slack_secret_key(&account_id, "slack-1"))
            .expect("slack read")
            .as_deref(),
        Some("slack-secret-stays")
    );
    assert_eq!(
        hub.secrets()
            .get_secret(&talk_secret_key(&account_id, "talk-1"))
            .expect("talk read")
            .as_deref(),
        Some("talk-secret-stays")
    );
    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(detail.identity, "joe@work.example");
    assert_eq!(
        hub.config().calendar_sources[0].url,
        "https://www.googleapis.com/calendar/v3/calendars/primary"
    );
}

#[test]
fn teams_plugin_and_secretless_ics_omit_reauthentication() {
    use xbabel_core::{
        AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, PluginAccountConfig,
        ProviderKind,
    };
    use xbabel_store::AccountConfig;

    let teams_id = AccountId("teams:org:1".into());
    let plugin_id = AccountId("plugin-1".into());
    let ics_id = AccountId("ics-1".into());
    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: teams_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: plugin_id.clone(),
                display_name: "Chat-Plugin".into(),
                provider: ProviderKind::ExternalPlugin("demo".into()),
                context: ContextKind::Work,
            },
            AccountConfig {
                id: ics_id.clone(),
                display_name: "Feiertage ZH".into(),
                provider: ProviderKind::ExternalPlugin("ics".into()),
                context: ContextKind::Personal,
            },
        ],
        calendar_sources: vec![CalendarSourceConfig {
            id: "src-ics".into(),
            account_id: ics_id.clone(),
            kind: CalendarSourceKind::IcsFeed,
            context: ContextKind::Personal,
            name: "Feiertage ZH".into(),
            color_hex: "#475569".into(),
            enabled: true,
            writable: false,
            url: "https://feiertage.ch/zh.ics".into(),
            username: None,
        }],
        plugin_accounts: vec![PluginAccountConfig {
            id: "src-plugin-1".into(),
            account_id: plugin_id.clone(),
            context: ContextKind::Work,
            name: "Chat-Plugin".into(),
            enabled: true,
            command: "/usr/bin/true".into(),
            args: Vec::new(),
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.secrets_mut()
        .set_secret(
            &xbabel_core::outlook_graph_secret_key(&teams_id),
            "eyJhbGciOi-teams-access-token",
        )
        .expect("graph token");

    hub.select_settings_account(teams_id.clone());
    let teams = hub.settings_account_detail().expect("teams detail");
    assert!(
        teams
            .actions
            .contains(&SettingsAccountAction::OpenTeamsWindow)
    );
    assert_eq!(
        hub.settings_account_action_label(SettingsAccountAction::OpenTeamsWindow),
        "Fenster öffnen"
    );
    assert!(!teams.actions.contains(&SettingsAccountAction::SignInAgain));
    assert!(
        hub.settings_account_reauthentication_form(&teams_id)
            .is_none()
    );

    hub.select_settings_account(plugin_id.clone());
    let plugin = hub.settings_account_detail().expect("plugin detail");
    assert!(!plugin.actions.contains(&SettingsAccountAction::SignInAgain));
    assert!(
        hub.settings_account_reauthentication_form(&plugin_id)
            .is_none()
    );

    hub.select_settings_account(ics_id.clone());
    let ics = hub.settings_account_detail().expect("ics detail");
    assert!(!ics.actions.contains(&SettingsAccountAction::SignInAgain));
    assert!(
        hub.settings_account_reauthentication_form(&ics_id)
            .is_none()
    );
}

#[test]
fn reauthentication_keeps_teams_token_cookie_and_client_secret_off_plain_storage() {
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
    let refresh = "1//replacement-refresh-token";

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
    hub.commit_settings_account_reauthentication(&google_id, refresh)
        .expect("replace grant");
    let teams_commit = hub.commit_settings_account_reauthentication(&teams.account_id, cookie);
    assert!(teams_commit.is_err());

    let stored = hub
        .secrets()
        .get_secret(&google_secret_key(&google_id))
        .expect("secret read")
        .expect("grant present");
    assert!(stored.contains(client_secret), "{stored}");
    assert!(stored.contains(refresh), "{stored}");
    assert!(!stored.contains(cookie), "{stored}");
    assert!(!stored.contains(token), "{stored}");
    assert_eq!(
        hub.secrets()
            .get_secret(&xbabel_core::outlook_graph_secret_key(&teams.account_id))
            .expect("graph read")
            .as_deref(),
        Some(token)
    );

    let config_text = std::fs::read_to_string(&config_path).expect("config.toml");
    let sqlite_bytes = std::fs::read(&sqlite_path).expect("sqlite bytes");
    let sqlite_text = String::from_utf8_lossy(&sqlite_bytes);
    let log_path = dir.path().join("diagnostics.log");
    let log_text = std::fs::read_to_string(&log_path).unwrap_or_default();
    for secret in [token, cookie, client_secret, refresh] {
        assert!(!config_text.contains(secret), "{secret}");
        assert!(!sqlite_text.contains(secret), "{secret}");
        assert!(!log_text.contains(secret), "{secret}");
    }
}

/// A Hub with one Google **Account** (`joe@work.example`) whose grant holds the OAuth client.
fn hub_with_google_account() -> (HubController, AccountId) {
    hub_with_google_account_email(Some("joe@work.example"))
}

/// A Hub with one Google **Account** named «Google Work», with or without an email.
fn hub_with_google_account_email(email: Option<&str>) -> (HubController, AccountId) {
    use xbabel_calendar::google::{GoogleCalendarInfo, GoogleOAuthSecret};

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let added = hub
        .add_google_calendar_sources(
            "Google Work".into(),
            email.map(str::to_string),
            ContextKind::Work,
            &GoogleOAuthSecret {
                client_id: "gcal-client-id".into(),
                client_secret: Some("google-client-secret-value".into()),
                refresh_token: "1//original-refresh".into(),
                token_endpoint: Some("https://oauth2.example.test/token".into()),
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
    let account_id = added[0].account_id.clone();
    (hub, account_id)
}

#[test]
fn google_reauthentication_form_is_a_browser_sign_in_with_the_stored_client() {
    let (hub, google_id) = hub_with_google_account();

    let form = hub
        .settings_account_reauthentication_form(&google_id)
        .expect("google form");

    assert_eq!(
        form.kind,
        SettingsAccountReauthenticationKind::GoogleBrowserSignIn {
            client_id: "gcal-client-id".into(),
            client_secret: Some("google-client-secret-value".into()),
        }
    );
}

#[test]
fn google_reauthentication_form_names_an_account_without_an_email_by_its_name() {
    let (hub, google_id) = hub_with_google_account_email(None);

    let form = hub
        .settings_account_reauthentication_form(&google_id)
        .expect("google form");

    assert_eq!(form.identity, "Google Work");
}

#[test]
fn google_reauthentication_form_debug_omits_the_client_secret() {
    let (hub, google_id) = hub_with_google_account();

    let form = hub
        .settings_account_reauthentication_form(&google_id)
        .expect("google form");

    let printed = format!("{form:?}");
    assert!(!printed.contains("google-client-secret-value"), "{printed}");
}

#[test]
fn caldav_reauthentication_form_keeps_the_secret_field() {
    use xbabel_calendar::caldav::DiscoveredCalendar;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let added = hub
        .add_caldav_sources(
            "iCloud",
            "joe@icloud.example.com",
            "old-app-password",
            ContextKind::Personal,
            vec![DiscoveredCalendar {
                name: "Familie".into(),
                url: "https://caldav.icloud.com/123/calendars/family/".into(),
                color_hex: "#F5C542".into(),
                writable: true,
            }],
        )
        .expect("caldav");
    let caldav_id = hub
        .config()
        .calendar_sources
        .iter()
        .find(|source| source.id == added[0])
        .expect("caldav source")
        .account_id
        .clone();

    let form = hub
        .settings_account_reauthentication_form(&caldav_id)
        .expect("caldav form");

    assert_eq!(form.kind, SettingsAccountReauthenticationKind::Secret);
}

fn stored_google_grant(hub: &HubController, account_id: &AccountId) -> String {
    hub.secrets()
        .get_secret(&google_secret_key(account_id))
        .expect("grant read")
        .expect("grant present")
}

#[test]
fn google_reauthentication_replaces_only_the_refresh_token_of_the_grant() {
    use xbabel_calendar::google::GoogleOAuthSecret;

    let (mut hub, google_id) = hub_with_google_account();

    hub.commit_settings_account_google_reauthentication(
        &google_id,
        "1//signed-in-again",
        &[],
        1_765_000_600,
    )
    .expect("commit");

    let stored: GoogleOAuthSecret =
        serde_json::from_str(&stored_google_grant(&hub, &google_id)).expect("grant json");
    assert_eq!(
        stored,
        GoogleOAuthSecret {
            client_id: "gcal-client-id".into(),
            client_secret: Some("google-client-secret-value".into()),
            refresh_token: "1//signed-in-again".into(),
            token_endpoint: Some("https://oauth2.example.test/token".into()),
            granted_at_epoch_secs: Some(1_765_000_600),
            scopes: Vec::new(),
        }
    );
}

#[test]
fn google_reauthentication_stores_the_grant_time() {
    use xbabel_calendar::google::GoogleOAuthSecret;

    let (mut hub, google_id) = hub_with_google_account();

    hub.commit_settings_account_google_reauthentication(
        &google_id,
        "1//signed-in-again",
        &[],
        1_765_000_600,
    )
    .expect("commit");

    let stored: GoogleOAuthSecret =
        serde_json::from_str(&stored_google_grant(&hub, &google_id)).expect("grant json");
    assert_eq!(stored.granted_at_epoch_secs, Some(1_765_000_600));
}

#[test]
fn google_reauthentication_keeps_the_account_and_its_calendar_sources() {
    let (mut hub, google_id) = hub_with_google_account();
    let source_id = hub.config().calendar_sources[0].id.clone();
    hub.set_context_default_calendar(ContextKind::Work, Some(source_id.clone()))
        .expect("default");
    let accounts = hub.config().accounts.clone();
    let sources = hub.config().calendar_sources.clone();

    hub.commit_settings_account_google_reauthentication(
        &google_id,
        "1//signed-in-again",
        &[],
        1_765_000_600,
    )
    .expect("commit");

    assert_eq!(hub.config().accounts, accounts);
    assert_eq!(hub.config().calendar_sources, sources);
    assert_eq!(
        hub.config().work_default_calendar_id.as_deref(),
        Some(source_id.as_str())
    );
}

#[test]
fn google_reauthentication_refuses_an_empty_refresh_token() {
    let (mut hub, google_id) = hub_with_google_account();
    let before = stored_google_grant(&hub, &google_id);

    let commit =
        hub.commit_settings_account_google_reauthentication(&google_id, "  ", &[], 1_765_000_600);

    assert!(commit.is_err());
    assert_eq!(stored_google_grant(&hub, &google_id), before);
}

#[test]
fn google_reauthentication_refuses_a_caldav_account() {
    use xbabel_calendar::caldav::DiscoveredCalendar;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_caldav_sources(
        "iCloud",
        "joe@icloud.example.com",
        "old-app-password",
        ContextKind::Personal,
        vec![DiscoveredCalendar {
            name: "Familie".into(),
            url: "https://caldav.icloud.com/123/calendars/family/".into(),
            color_hex: "#F5C542".into(),
            writable: true,
        }],
    )
    .expect("caldav");
    let caldav_id = hub.config().calendar_sources[0].account_id.clone();

    let commit = hub.commit_settings_account_google_reauthentication(
        &caldav_id,
        "1//new",
        &[],
        1_765_000_600,
    );

    assert!(commit.is_err());
    assert_eq!(
        hub.secrets()
            .get_secret(&caldav_secret_key(&caldav_id))
            .expect("caldav read")
            .as_deref(),
        Some("old-app-password")
    );
    assert_eq!(
        hub.secrets()
            .get_secret(&google_secret_key(&caldav_id))
            .expect("google read"),
        None
    );
}

/// A Google **Account** whose grant the sync at 1_765_000_000 refused, signed in again
/// in the browser at 1_765_000_600.
fn google_account_signed_in_again_after_a_refusal() -> (HubController, AccountId) {
    let (mut hub, google_id) = hub_with_google_account();
    let source = hub.config().calendar_sources[0].clone();
    let refused = SourceSyncError {
        source_id: source.id.clone(),
        source_name: source.name.clone(),
        message: r#"Google Token-Refresh HTTP 400: {"error":"invalid_grant","error_description":"Token has been expired or revoked."}"#.into(),
    };
    hub.apply_fetched_sync(Vec::new(), 0, vec![refused], 1_765_000_000)
        .expect("apply");
    hub.select_settings_account(google_id.clone());
    assert_eq!(
        hub.settings_account_detail().expect("expired").status_text,
        "Anmeldung nötig"
    );
    hub.commit_settings_account_google_reauthentication(
        &google_id,
        "1//signed-in-again",
        &[],
        1_765_000_600,
    )
    .expect("commit");
    (hub, google_id)
}

#[test]
fn google_reauthentication_clears_the_expired_google_session() {
    let (hub, _) = google_account_signed_in_again_after_a_refusal();

    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(
        (detail.status, detail.status_text.as_str()),
        (SettingsAccountStatus::Ok, "Bereit")
    );
}

#[test]
fn google_reauthentication_drops_the_refused_grant_from_the_sync_error_lines() {
    let (hub, _) = google_account_signed_in_again_after_a_refusal();

    let lines: Vec<String> = hub
        .last_sync_errors()
        .iter()
        .map(|error| hub.sync_error_shown_line(error))
        .filter(|line| line.contains("invalid_grant"))
        .collect();
    assert_eq!(lines, Vec::<String>::new());
}

#[test]
fn google_reauthentication_keeps_the_grant_off_plain_storage() {
    use xbabel_calendar::google::{GoogleCalendarInfo, GoogleOAuthSecret};

    struct DiagnosticsGuard;
    impl Drop for DiagnosticsGuard {
        fn drop(&mut self) {
            xbabel_core::diagnostics::clear_installed_for_test();
        }
    }

    let client_secret = "google-client-secret-value";
    let refresh = "1//browser-sign-in-refresh-token";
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

    let _ = hub.settings_account_reauthentication_form(&google_id);
    hub.commit_settings_account_google_reauthentication(&google_id, refresh, &[], 1_765_000_600)
        .expect("commit");

    let config_text = std::fs::read_to_string(&config_path).expect("config.toml");
    let sqlite_text =
        String::from_utf8_lossy(&std::fs::read(&sqlite_path).expect("sqlite")).into_owned();
    let log_text = std::fs::read_to_string(dir.path().join("diagnostics.log")).unwrap_or_default();
    for secret in [client_secret, refresh] {
        assert!(!config_text.contains(secret), "{secret}");
        assert!(!sqlite_text.contains(secret), "{secret}");
        assert!(!log_text.contains(secret), "{secret}");
    }
}

#[test]
fn google_signed_in_again_notice_reads_in_english_for_an_english_hub() {
    let (mut hub, _) = hub_with_google_account();
    hub.resolve_interface_language("en");

    assert_eq!(
        hub.settings_google_signed_in_again("joe@work.example"),
        "joe@work.example is signed in to Google again."
    );
}

#[test]
fn google_reauthentication_refuses_a_caldav_account_holding_an_orphaned_grant() {
    use xbabel_calendar::caldav::DiscoveredCalendar;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_caldav_sources(
        "iCloud",
        "joe@icloud.example.com",
        "old-app-password",
        ContextKind::Personal,
        vec![DiscoveredCalendar {
            name: "Familie".into(),
            url: "https://caldav.icloud.com/123/calendars/family/".into(),
            color_hex: "#F5C542".into(),
            writable: true,
        }],
    )
    .expect("caldav");
    let caldav_id = hub.config().calendar_sources[0].account_id.clone();
    let orphan = r#"{"client_id":"gcal-client-id","refresh_token":"1//orphaned"}"#;
    hub.secrets_mut()
        .set_secret(&google_secret_key(&caldav_id), orphan)
        .expect("orphaned grant");

    let commit = hub.commit_settings_account_google_reauthentication(
        &caldav_id,
        "1//new",
        &[],
        1_765_000_600,
    );

    assert!(commit.is_err());
    assert_eq!(stored_google_grant(&hub, &caldav_id), orphan);
}

/// Counts keyring reads; the OS keyring answers each one over D-Bus.
struct CountingSecretStore {
    inner: InMemorySecretStore,
    reads: std::rc::Rc<std::cell::Cell<usize>>,
}

impl SecretStore for CountingSecretStore {
    fn get_secret(&self, key: &str) -> Result<Option<String>, ProviderError> {
        self.reads.set(self.reads.get() + 1);
        self.inner.get_secret(key)
    }
    fn set_secret(&mut self, key: &str, value: &str) -> Result<(), ProviderError> {
        self.inner.set_secret(key, value)
    }
    fn delete_secret(&mut self, key: &str) -> Result<(), ProviderError> {
        self.inner.delete_secret(key)
    }
}

#[test]
fn a_repeated_account_detail_reads_the_keyring_no_more() {
    use xbabel_calendar::caldav::DiscoveredCalendar;

    let reads = std::rc::Rc::new(std::cell::Cell::new(0));
    let secrets = CountingSecretStore {
        inner: InMemorySecretStore::default(),
        reads: reads.clone(),
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(secrets),
    )
    .expect("boot");
    let added = hub
        .add_caldav_sources(
            "iCloud",
            "joe@icloud.example.com",
            "app-password",
            ContextKind::Personal,
            vec![DiscoveredCalendar {
                name: "Familie".into(),
                url: "https://caldav.icloud.com/123/calendars/family/".into(),
                color_hex: "#F5C542".into(),
                writable: true,
            }],
        )
        .expect("caldav");
    let caldav_id = hub
        .config()
        .calendar_sources
        .iter()
        .find(|source| source.id == added[0])
        .expect("caldav source")
        .account_id
        .clone();
    hub.select_settings_account(caldav_id);
    hub.settings_account_detail().expect("first detail");
    let reads_after_first = reads.get();

    let again = hub.settings_account_detail().expect("second detail");

    assert!(again.actions.contains(&SettingsAccountAction::SignInAgain));
    assert_eq!(reads.get(), reads_after_first);
}

#[test]
fn a_deleted_keyring_secret_withdraws_sign_in_again_from_a_seen_account_detail() {
    use xbabel_calendar::caldav::DiscoveredCalendar;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let added = hub
        .add_caldav_sources(
            "iCloud",
            "joe@icloud.example.com",
            "app-password",
            ContextKind::Personal,
            vec![DiscoveredCalendar {
                name: "Familie".into(),
                url: "https://caldav.icloud.com/123/calendars/family/".into(),
                color_hex: "#F5C542".into(),
                writable: true,
            }],
        )
        .expect("caldav");
    let caldav_id = hub
        .config()
        .calendar_sources
        .iter()
        .find(|source| source.id == added[0])
        .expect("caldav source")
        .account_id
        .clone();
    hub.select_settings_account(caldav_id.clone());
    hub.settings_account_detail().expect("seen detail");

    hub.secrets_mut()
        .delete_secret(&caldav_secret_key(&caldav_id))
        .expect("delete");

    let detail = hub.settings_account_detail().expect("detail");
    assert!(!detail.actions.contains(&SettingsAccountAction::SignInAgain));
}
