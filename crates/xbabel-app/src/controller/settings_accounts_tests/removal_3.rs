use super::*;

#[test]
fn committing_last_source_of_source_only_account_removes_list_row_and_secrets() {
    use xbabel_core::{AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind};

    let account_id = AccountId("caldav:orphan".into());
    let source_id = "cal-orphan";
    let config = HubConfig {
        calendar_sources: vec![CalendarSourceConfig {
            id: source_id.into(),
            account_id: account_id.clone(),
            kind: CalendarSourceKind::CalDav,
            context: ContextKind::Work,
            name: "Privatkalender".into(),
            color_hex: "#60A5FA".into(),
            enabled: true,
            writable: true,
            url: "https://cal.example.ch".into(),
            username: Some("joe".into()),
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(
        config,
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
    )
    .expect("boot");
    hub.secrets_mut()
        .set_secret(&caldav_secret_key(&account_id), "account-secret")
        .expect("secret");
    assert_eq!(hub.settings_account_count(), 1);

    hub.arm_settings_source_removal(source_id).expect("armed");
    hub.commit_settings_source_removal().expect("commit");

    assert!(hub.settings_source_removal_question().is_none());
    assert!(hub.config().calendar_sources.is_empty());
    assert_eq!(hub.settings_account_count(), 0);
    assert_eq!(
        hub.secrets()
            .get_secret(&caldav_secret_key(&account_id))
            .expect("secret read"),
        None
    );
}

#[test]
fn source_removal_question_omits_account_leaving_when_account_stays() {
    use xbabel_core::{
        AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
    };
    use xbabel_store::AccountConfig;

    let sibling_id = AccountId("ics:siblings".into());
    let configured_id = AccountId("teams:org:1".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: configured_id.clone(),
            display_name: "Example AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        calendar_sources: vec![
            CalendarSourceConfig {
                id: "ics-a".into(),
                account_id: sibling_id.clone(),
                kind: CalendarSourceKind::IcsFeed,
                context: ContextKind::Personal,
                name: "Feiertage ZH".into(),
                color_hex: "#475569".into(),
                enabled: true,
                writable: false,
                url: "https://feiertage.ch/zh.ics".into(),
                username: None,
            },
            CalendarSourceConfig {
                id: "ics-b".into(),
                account_id: sibling_id.clone(),
                kind: CalendarSourceKind::IcsFeed,
                context: ContextKind::Personal,
                name: "Schulferien".into(),
                color_hex: "#94A3B8".into(),
                enabled: true,
                writable: false,
                url: "https://feiertage.ch/schulferien.ics".into(),
                username: None,
            },
            CalendarSourceConfig {
                id: "teams-cal".into(),
                account_id: configured_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Kalender".into(),
                color_hex: "#60A5FA".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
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

    let sibling_question = hub
        .arm_settings_source_removal("ics-a")
        .expect("arm sibling");
    assert_eq!(
        sibling_question.prompt,
        "«Feiertage ZH»: der lokale Bestand dieser Quelle geht verloren."
    );
    assert!(!sibling_question.prompt.contains("verlässt die Liste"));
    hub.commit_settings_source_removal()
        .expect("commit sibling");
    assert_eq!(hub.settings_account_count(), 2);
    assert!(
        hub.collect_settings_account_summaries()
            .iter()
            .any(|summary| summary.account_id == sibling_id)
    );

    let configured_question = hub
        .arm_settings_source_removal("teams-cal")
        .expect("arm configured");
    assert_eq!(
        configured_question.prompt,
        "«Kalender»: der lokale Bestand dieser Quelle geht verloren."
    );
    assert!(!configured_question.prompt.contains("verlässt die Liste"));
    hub.commit_settings_source_removal()
        .expect("commit configured");
    assert_eq!(hub.settings_account_count(), 2);
    assert!(
        hub.collect_settings_account_summaries()
            .iter()
            .any(|summary| summary.account_id == configured_id)
    );
    assert!(
        hub.config()
            .calendar_sources
            .iter()
            .all(|source| source.id != "teams-cal")
    );
    assert_eq!(hub.config().accounts.len(), 1);
}

#[test]
fn arming_source_removal_disarms_account_and_other_source_and_deletes_nothing() {
    use xbabel_core::{
        AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
    };
    use xbabel_store::AccountConfig;

    let account_id = AccountId("teams:org:1".into());
    let first_id = "cal-first";
    let second_id = "cal-second";
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: account_id.clone(),
            display_name: "Example AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        calendar_sources: vec![
            CalendarSourceConfig {
                id: first_id.into(),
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
                id: second_id.into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Feiertage".into(),
                color_hex: "#475569".into(),
                enabled: true,
                writable: false,
                url: "https://graph.microsoft.com/v1.0/me/calendars/holidays".into(),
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
    hub.secrets_mut()
        .set_secret(&caldav_secret_key(&account_id), "stays")
        .expect("secret");
    hub.select_settings_account(account_id.clone());
    hub.arm_settings_account_removal(&account_id)
        .expect("arm account");
    hub.arm_settings_source_removal(first_id)
        .expect("arm first source");

    assert!(hub.settings_account_removal_question().is_none());
    let first = hub
        .settings_source_removal_question()
        .expect("first source armed");
    assert_eq!(first.source_id, first_id);

    hub.arm_settings_source_removal(second_id)
        .expect("arm second source");
    let second = hub
        .settings_source_removal_question()
        .expect("second source armed");
    assert_eq!(second.source_id, second_id);
    assert!(hub.settings_account_removal_question().is_none());

    let detail = hub.settings_account_detail().expect("detail");
    assert!(!detail.calendar_sources[0].removal_armed);
    assert!(detail.calendar_sources[1].removal_armed);
    assert!(!detail.actions.contains(&SettingsAccountAction::Disconnect));
    assert_eq!(hub.config().accounts.len(), 1);
    assert_eq!(hub.config().calendar_sources.len(), 2);
    assert_eq!(
        hub.secrets()
            .get_secret(&caldav_secret_key(&account_id))
            .expect("secret read")
            .as_deref(),
        Some("stays")
    );
}

#[test]
fn commit_settings_source_removal_without_arm_returns_not_armed() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("en");

    let err = hub
        .commit_settings_source_removal()
        .expect_err("unarmed commit must fail");
    assert_eq!(err.message, hub.settings_source_removal_not_armed());
    assert!(hub.settings_source_removal_question().is_none());
}

#[test]
fn arming_account_removal_disarms_source_and_keeps_disconnect_on_card() {
    use xbabel_core::{
        AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
    };
    use xbabel_store::AccountConfig;

    let account_id = AccountId("teams:org:1".into());
    let source_id = "cal-1";
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: account_id.clone(),
            display_name: "Example AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        calendar_sources: vec![CalendarSourceConfig {
            id: source_id.into(),
            account_id: account_id.clone(),
            kind: CalendarSourceKind::OutlookTeams,
            context: ContextKind::Work,
            name: "Kalender".into(),
            color_hex: "#60A5FA".into(),
            enabled: true,
            writable: true,
            url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
            username: None,
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(
        config,
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
    )
    .expect("boot");
    hub.secrets_mut()
        .set_secret(&caldav_secret_key(&account_id), "stays")
        .expect("secret");
    hub.select_settings_account(account_id.clone());
    hub.arm_settings_source_removal(source_id)
        .expect("arm source");

    hub.arm_settings_account_removal(&account_id)
        .expect("arm account");

    assert!(hub.settings_source_removal_question().is_none());
    let account_question = hub
        .settings_account_removal_question()
        .expect("account armed");
    assert_eq!(account_question.account_id, account_id);

    let detail = hub.settings_account_detail().expect("detail");
    assert!(!detail.calendar_sources[0].removal_armed);
    assert!(detail.actions.contains(&SettingsAccountAction::Disconnect));
    assert!(
        detail
            .actions
            .contains(&SettingsAccountAction::CancelRemoval)
    );
    assert_eq!(hub.config().accounts.len(), 1);
    assert_eq!(hub.config().calendar_sources.len(), 1);
    assert_eq!(hub.config().calendar_sources[0].id, source_id);
    assert_eq!(
        hub.secrets()
            .get_secret(&caldav_secret_key(&account_id))
            .expect("secret read")
            .as_deref(),
        Some("stays")
    );
}

#[test]
fn removing_the_current_default_clears_it_and_selects_no_other() {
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
    hub.arm_settings_source_removal(default_id).expect("armed");
    hub.commit_settings_source_removal().expect("commit");

    assert!(hub.config().work_default_calendar_id.is_none());
    assert_eq!(
        hub.config()
            .calendar_sources
            .iter()
            .map(|source| source.id.as_str())
            .collect::<Vec<_>>(),
        vec![other_id]
    );
}

#[test]
fn armed_source_removal_mentions_default_loss_only_when_source_is_default() {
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

    let default_question = hub
        .arm_settings_source_removal(default_id)
        .expect("armed default");
    assert_eq!(
        default_question.prompt,
        "«Kalender»: der lokale Bestand dieser Quelle geht verloren. Der Standard dieses Kontexts geht verloren."
    );
    assert!(
        !default_question.prompt.contains("Pikett"),
        "must not name a successor"
    );

    let other_question = hub
        .arm_settings_source_removal(other_id)
        .expect("armed other");
    assert_eq!(
        other_question.prompt,
        "«Pikett»: der lokale Bestand dieser Quelle geht verloren."
    );
}
