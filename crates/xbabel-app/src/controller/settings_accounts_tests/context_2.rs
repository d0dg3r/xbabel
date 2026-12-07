use super::*;

#[test]
fn switching_account_context_clears_a_departed_default_calendar() {
    use xbabel_core::{
        AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
    };
    use xbabel_store::AccountConfig;

    let moved = AccountId("teams:org:1".into());
    let staying = AccountId("google:1".into());
    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: moved.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: staying.clone(),
                display_name: "Google Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            },
        ],
        calendar_sources: vec![
            CalendarSourceConfig {
                id: "cal-moved".into(),
                account_id: moved.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Arbeit".into(),
                color_hex: "#60A5FA".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                username: Some("joe@example.com".into()),
            },
            CalendarSourceConfig {
                id: "cal-stay".into(),
                account_id: staying,
                kind: CalendarSourceKind::GoogleCalendar,
                context: ContextKind::Personal,
                name: "Privat".into(),
                color_hex: "#4285F4".into(),
                enabled: true,
                writable: true,
                url: "https://www.googleapis.com/calendar/v3/calendars/primary".into(),
                username: Some("joe@gmail.example.com".into()),
            },
        ],
        work_default_calendar_id: Some("cal-moved".into()),
        personal_default_calendar_id: Some("cal-stay".into()),
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.set_settings_account_context(&moved, ContextKind::Personal)
        .expect("switch context");

    assert_eq!(hub.config().work_default_calendar_id, None);
    assert_eq!(
        hub.config().personal_default_calendar_id.as_deref(),
        Some("cal-stay")
    );
}

#[test]
fn set_context_default_calendar_rejects_a_switched_off_source() {
    use xbabel_core::{
        AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
    };
    use xbabel_store::AccountConfig;

    let account_id = AccountId("teams:org:1".into());
    let source_id = "src-off";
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
            name: "Aus".into(),
            color_hex: "#60A5FA".into(),
            enabled: false,
            writable: true,
            url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
            username: None,
        }],
        work_default_calendar_id: None,
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(
        config,
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
    )
    .expect("boot");

    let err = hub
        .set_context_default_calendar(ContextKind::Work, Some(source_id.into()))
        .expect_err("switched-off source must not become the default");
    assert!(hub.config().work_default_calendar_id.is_none(), "{err}");
}

#[test]
fn set_context_default_calendar_rejects_a_read_only_source() {
    use xbabel_core::{AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind};

    let account_id = AccountId("ics:1".into());
    let source_id = "src-ro";
    let config = HubConfig {
        calendar_sources: vec![CalendarSourceConfig {
            id: source_id.into(),
            account_id: account_id.clone(),
            kind: CalendarSourceKind::IcsFeed,
            context: ContextKind::Work,
            name: "Feiertage CH".into(),
            color_hex: "#F59E0B".into(),
            enabled: true,
            writable: false,
            url: "https://example.ch/holidays.ics".into(),
            username: None,
        }],
        work_default_calendar_id: None,
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(
        config,
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
    )
    .expect("boot");

    let err = hub
        .set_context_default_calendar(ContextKind::Work, Some(source_id.into()))
        .expect_err("read-only source must not become the default");
    assert!(hub.config().work_default_calendar_id.is_none(), "{err}");
}

#[test]
fn set_context_default_calendar_rejects_a_source_of_the_other_context() {
    use xbabel_core::{
        AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
    };
    use xbabel_store::AccountConfig;

    let account_id = AccountId("teams:personal:1".into());
    let source_id = "src-personal";
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: account_id.clone(),
            display_name: "Privat".into(),
            provider: ProviderKind::TeamsPersonal,
            context: ContextKind::Personal,
        }],
        calendar_sources: vec![CalendarSourceConfig {
            id: source_id.into(),
            account_id: account_id.clone(),
            kind: CalendarSourceKind::OutlookTeams,
            context: ContextKind::Personal,
            name: "Privatkalender".into(),
            color_hex: "#60A5FA".into(),
            enabled: true,
            writable: true,
            url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
            username: None,
        }],
        work_default_calendar_id: None,
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(
        config,
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
    )
    .expect("boot");

    let err = hub
        .set_context_default_calendar(ContextKind::Work, Some(source_id.into()))
        .expect_err("Personal source must not become the Work default");
    assert!(hub.config().work_default_calendar_id.is_none(), "{err}");
}

#[test]
fn account_card_and_context_choice_set_the_same_context_default() {
    use xbabel_core::{
        AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
    };
    use xbabel_store::AccountConfig;

    let account_id = AccountId("teams:org:1".into());
    let source_id = "src-work";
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
        work_default_calendar_id: None,
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(
        config,
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
    )
    .expect("boot");
    hub.select_settings_account(account_id.clone());

    hub.set_context_default_calendar(ContextKind::Work, Some(source_id.into()))
        .expect("Context choice and Account card share this API");

    assert_eq!(
        hub.config().work_default_calendar_id.as_deref(),
        Some(source_id)
    );
    let detail = hub.settings_account_detail().expect("detail");
    assert!(detail.calendar_sources[0].default_for_work);
    assert!(!detail.calendar_sources[0].can_set_as_default);
    assert!(!detail.calendar_sources[1].default_for_work);
    assert!(detail.calendar_sources[1].can_set_as_default);
}

#[test]
fn mixed_list_and_default_choice_rows_include_the_account_hub_label() {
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
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: personal_id.clone(),
                display_name: "Microsoft Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            },
        ],
        calendar_sources: vec![
            CalendarSourceConfig {
                id: "src-work".into(),
                account_id: work_id,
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
                id: "src-personal".into(),
                account_id: personal_id,
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Personal,
                name: "Kalender".into(),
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

    let mixed = hub.settings_mixed_calendar_rows();
    assert_eq!(mixed.len(), 2);
    assert_eq!(mixed[0].name, "Kalender");
    assert_eq!(mixed[0].account_label, "Example AG");
    assert_eq!(mixed[1].name, "Kalender");
    assert_eq!(mixed[1].account_label, "Microsoft Privat");

    let work_choice = hub.settings_eligible_default_calendars(ContextKind::Work);
    assert_eq!(work_choice.len(), 1);
    assert_eq!(work_choice[0].name, "Kalender");
    assert_eq!(work_choice[0].account_label, "Example AG");

    let personal_choice = hub.settings_eligible_default_calendars(ContextKind::Personal);
    assert_eq!(personal_choice.len(), 1);
    assert_eq!(personal_choice[0].name, "Kalender");
    assert_eq!(personal_choice[0].account_label, "Microsoft Privat");
}

#[test]
fn account_card_calendar_rows_omit_account_label_and_keep_distinct_colors() {
    use xbabel_core::{
        AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
    };
    use xbabel_store::AccountConfig;

    let account_id = AccountId("teams:org:1".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: account_id.clone(),
            display_name: "Example AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        calendar_sources: vec![
            CalendarSourceConfig {
                id: "src-a".into(),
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
                id: "src-b".into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Kalender".into(),
                color_hex: "#F59E0B".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendars/b".into(),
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
    hub.select_settings_account(account_id);

    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(detail.calendar_sources.len(), 2);
    assert_eq!(detail.calendar_sources[0].name, "Kalender");
    assert_eq!(detail.calendar_sources[1].name, "Kalender");
    assert!(detail.calendar_sources[0].account_label.is_none());
    assert!(detail.calendar_sources[1].account_label.is_none());
    assert_eq!(detail.calendar_sources[0].color_hex, "#60A5FA");
    assert_eq!(detail.calendar_sources[1].color_hex, "#F59E0B");
}
