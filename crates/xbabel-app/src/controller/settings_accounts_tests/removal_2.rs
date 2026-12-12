use super::*;

#[test]
fn cancelling_source_removal_clears_the_question_and_keeps_the_source() {
    use xbabel_core::{
        AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        UnifiedEvent,
    };
    use xbabel_store::{AccountConfig, HubStore};

    let account_id = AccountId("teams:org:1".into());
    let source_id = "src-teams-1";
    let sibling_id = "src-teams-2";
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
                username: Some("joe@example.com".into()),
            },
            CalendarSourceConfig {
                id: sibling_id.into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Ferien".into(),
                color_hex: "#94A3B8".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendars/ferien".into(),
                username: Some("joe@example.com".into()),
            },
        ],
        ..HubConfig::default()
    };
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_unified_event(&UnifiedEvent {
            id: "ev-only".into(),
            ical_uid: Some("uid-only".into()),
            title: "Stand-up".into(),
            start_epoch_secs: 1_700_000_000,
            end_epoch_secs: 1_700_003_600,
            all_day_date: None,
            all_day_end_date: None,
            description: None,
            location: None,
            source_accounts: vec![account_id.clone()],
            source_ids: vec![source_id.into()],
            read_only: false,
            rsvp_status: None,
            remote_href: None,
            etag: None,
            meeting_links: Vec::new(),
            organizer_address: None,
            attendee_addresses: Vec::new(),
        })
        .expect("seed event");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.secrets_mut()
        .set_secret(
            &xbabel_core::outlook_graph_secret_key(&account_id),
            "graph-token-stays",
        )
        .expect("secret");
    hub.arm_settings_source_removal(source_id).expect("armed");

    hub.cancel_settings_source_removal();

    assert!(hub.settings_source_removal_question().is_none());
    assert_eq!(hub.config().calendar_sources.len(), 2);
    assert_eq!(hub.config().accounts.len(), 1);
    assert_eq!(
        hub.secrets()
            .get_secret(&xbabel_core::outlook_graph_secret_key(&account_id))
            .expect("secret read")
            .as_deref(),
        Some("graph-token-stays")
    );
    assert_eq!(hub.visible_events().len(), 1);
}

#[test]
fn committing_calendar_source_removal_keeps_siblings_account_session_and_account_secret() {
    use xbabel_core::{
        AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
    };
    use xbabel_store::AccountConfig;

    let account_id = AccountId("teams:org:1".into());
    let source_id = "src-teams-1";
    let sibling_id = "src-teams-2";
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
                username: Some("joe@example.com".into()),
            },
            CalendarSourceConfig {
                id: sibling_id.into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Ferien".into(),
                color_hex: "#94A3B8".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendars/ferien".into(),
                username: Some("joe@example.com".into()),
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
        .set_secret(
            &xbabel_core::outlook_graph_secret_key(&account_id),
            "graph-token-stays",
        )
        .expect("secret");
    hub.mark_session_teams_client(&account_id);
    assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);

    hub.arm_settings_source_removal(source_id).expect("armed");
    hub.commit_settings_source_removal().expect("commit");

    assert!(hub.settings_source_removal_question().is_none());
    assert_eq!(
        hub.config()
            .calendar_sources
            .iter()
            .map(|source| source.id.as_str())
            .collect::<Vec<_>>(),
        vec![sibling_id]
    );
    assert_eq!(hub.config().accounts.len(), 1);
    assert_eq!(hub.config().accounts[0].id, account_id);
    assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
    assert_eq!(
        hub.secrets()
            .get_secret(&xbabel_core::outlook_graph_secret_key(&account_id))
            .expect("secret read")
            .as_deref(),
        Some("graph-token-stays")
    );
}

#[test]
fn committing_mail_source_removal_drops_its_imap_secret_and_keeps_account_secret() {
    use xbabel_core::{
        AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, MailSourceConfig,
        MailSourceKind, ProviderKind,
    };
    use xbabel_store::AccountConfig;

    let account_id = AccountId("acct:mixed".into());
    let mail_id = "mail-1";
    let cal_id = "cal-1";
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: account_id.clone(),
            display_name: "Gemischt".into(),
            provider: ProviderKind::ExternalPlugin("caldav".into()),
            context: ContextKind::Work,
        }],
        calendar_sources: vec![CalendarSourceConfig {
            id: cal_id.into(),
            account_id: account_id.clone(),
            kind: CalendarSourceKind::CalDav,
            context: ContextKind::Work,
            name: "Kalender".into(),
            color_hex: "#60A5FA".into(),
            enabled: true,
            writable: true,
            url: "https://cal.example.ch".into(),
            username: Some("joe".into()),
        }],
        mail_sources: vec![MailSourceConfig {
            id: mail_id.into(),
            account_id: account_id.clone(),
            kind: MailSourceKind::Imap,
            context: ContextKind::Work,
            name: "Posteingang".into(),
            enabled: true,
            url: "imap.example.ch".into(),
            username: Some("joe".into()),
            imap_port: Some(993),
            invitation_calendar_id: None,
            invitation_scan: None,
            smtp_host: None,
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
        .expect("account secret");
    hub.secrets_mut()
        .set_secret(&imap_secret_key(&account_id, mail_id), "imap-secret")
        .expect("imap secret");

    hub.arm_settings_source_removal(mail_id).expect("armed");
    hub.commit_settings_source_removal().expect("commit");

    assert!(hub.config().mail_sources.is_empty());
    assert_eq!(hub.config().calendar_sources.len(), 1);
    assert_eq!(hub.config().accounts.len(), 1);
    assert_eq!(
        hub.secrets()
            .get_secret(&caldav_secret_key(&account_id))
            .expect("account secret read")
            .as_deref(),
        Some("account-secret")
    );
    assert_eq!(
        hub.secrets()
            .get_secret(&imap_secret_key(&account_id, mail_id))
            .expect("imap secret read"),
        None
    );
}

#[test]
fn committing_calendar_source_removal_drops_events_that_used_only_that_source() {
    use xbabel_core::{
        AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        UnifiedEvent,
    };
    use xbabel_store::{AccountConfig, HubStore};

    let account_id = AccountId("teams:org:1".into());
    let source_id = "src-drop";
    let sibling_id = "src-keep";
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
                name: "Drop".into(),
                color_hex: "#60A5FA".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                username: None,
            },
            CalendarSourceConfig {
                id: sibling_id.into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Keep".into(),
                color_hex: "#94A3B8".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendars/keep".into(),
                username: None,
            },
        ],
        ..HubConfig::default()
    };
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_unified_event(&UnifiedEvent {
            id: "ev-only".into(),
            ical_uid: Some("uid-only".into()),
            title: "Only dropped".into(),
            start_epoch_secs: 1_700_000_000,
            end_epoch_secs: 1_700_003_600,
            all_day_date: None,
            all_day_end_date: None,
            description: None,
            location: None,
            source_accounts: vec![account_id.clone()],
            source_ids: vec![source_id.into()],
            read_only: false,
            rsvp_status: None,
            remote_href: None,
            etag: None,
            meeting_links: Vec::new(),
            organizer_address: None,
            attendee_addresses: Vec::new(),
        })
        .expect("seed");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");

    hub.arm_settings_source_removal(source_id).expect("armed");
    hub.commit_settings_source_removal().expect("commit");

    assert!(hub.visible_events().is_empty());
}

#[test]
fn committing_calendar_source_removal_keeps_merged_events_without_that_source() {
    use xbabel_core::{
        AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        UnifiedEvent,
    };
    use xbabel_store::{AccountConfig, HubStore};

    let account_id = AccountId("teams:org:1".into());
    let source_id = "src-drop";
    let sibling_id = "src-keep";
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
                name: "Drop".into(),
                color_hex: "#60A5FA".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                username: None,
            },
            CalendarSourceConfig {
                id: sibling_id.into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Keep".into(),
                color_hex: "#94A3B8".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendars/keep".into(),
                username: None,
            },
        ],
        ..HubConfig::default()
    };
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .upsert_unified_event(&UnifiedEvent {
            id: "ev-merged".into(),
            ical_uid: Some("uid-merged".into()),
            title: "Merged".into(),
            start_epoch_secs: 1_700_000_000,
            end_epoch_secs: 1_700_003_600,
            all_day_date: None,
            all_day_end_date: None,
            description: None,
            location: None,
            source_accounts: vec![account_id.clone()],
            source_ids: vec![source_id.into(), sibling_id.into()],
            read_only: false,
            rsvp_status: None,
            remote_href: None,
            etag: None,
            meeting_links: Vec::new(),
            organizer_address: None,
            attendee_addresses: Vec::new(),
        })
        .expect("seed");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");

    hub.arm_settings_source_removal(source_id).expect("armed");
    hub.commit_settings_source_removal().expect("commit");

    let events = hub.visible_events();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].id, "ev-merged");
    assert_eq!(events[0].source_ids, vec![sibling_id]);
}

#[test]
fn committing_mail_source_removal_drops_its_mail_messages() {
    use xbabel_core::{
        AccountId, ContextFilter, ContextKind, MailMessage, MailSourceConfig, MailSourceKind,
    };

    let account_id = AccountId("imap:1".into());
    let mail_id = "mail-drop";
    let keep_id = "mail-keep";
    let config = HubConfig {
        mail_sources: vec![
            MailSourceConfig {
                id: mail_id.into(),
                account_id: account_id.clone(),
                kind: MailSourceKind::Imap,
                context: ContextKind::Work,
                name: "Drop".into(),
                enabled: true,
                url: "imap.example.ch".into(),
                username: Some("joe".into()),
                imap_port: Some(993),
                invitation_calendar_id: None,
                invitation_scan: None,
                smtp_host: None,
            },
            MailSourceConfig {
                id: keep_id.into(),
                account_id: account_id.clone(),
                kind: MailSourceKind::Imap,
                context: ContextKind::Work,
                name: "Keep".into(),
                enabled: true,
                url: "imap2.example.ch".into(),
                username: Some("joe".into()),
                imap_port: Some(993),
                invitation_calendar_id: None,
                invitation_scan: None,
                smtp_host: None,
            },
        ],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(
        config,
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
    )
    .expect("boot");
    let person_id = hub
        .person_mail_index_mut()
        .ensure_person_for_email("Ada", "ada@ch.example.com");
    hub.person_mail_index_mut().ingest_mail(vec![
        MailMessage {
            id: "m-drop".into(),
            source_id: mail_id.into(),
            context: ContextKind::Work,
            subject: "Gone".into(),
            snippet: "bye".into(),
            sent_at_epoch_secs: 1_700_000_000,
            from: vec!["ada@ch.example.com".into()],
            to: vec!["joe@ch.example.com".into()],
            cc: Vec::new(),
            bcc: Vec::new(),
            body: None,
            attachments: Vec::new(),
        },
        MailMessage {
            id: "m-keep".into(),
            source_id: keep_id.into(),
            context: ContextKind::Work,
            subject: "Stays".into(),
            snippet: "hi".into(),
            sent_at_epoch_secs: 1_700_000_100,
            from: vec!["ada@ch.example.com".into()],
            to: vec!["joe@ch.example.com".into()],
            cc: Vec::new(),
            bcc: Vec::new(),
            body: None,
            attachments: Vec::new(),
        },
    ]);

    hub.arm_settings_source_removal(mail_id).expect("armed");
    hub.commit_settings_source_removal().expect("commit");

    let subjects: Vec<_> = hub
        .person_mail_index()
        .history_for(&person_id, ContextFilter::All, 1_700_100_000)
        .into_iter()
        .map(|message| message.subject)
        .collect();
    assert_eq!(subjects, vec!["Stays".to_string()]);
}

#[test]
fn committing_address_book_source_removal_keeps_people_from_another_source() {
    use xbabel_core::{
        AccountId, AddressBookEntry, AddressBookSourceConfig, AddressBookSourceKind, ContextKind,
    };

    let account_id = AccountId("carddav:1".into());
    let drop_id = "ab-drop";
    let keep_id = "ab-keep";
    let config = HubConfig {
        address_book_sources: vec![
            AddressBookSourceConfig {
                id: drop_id.into(),
                account_id: account_id.clone(),
                kind: AddressBookSourceKind::CardDav,
                context: ContextKind::Work,
                name: "Drop".into(),
                enabled: true,
                url: "https://contacts.example.ch/drop".into(),
                username: Some("joe".into()),
            },
            AddressBookSourceConfig {
                id: keep_id.into(),
                account_id: account_id.clone(),
                kind: AddressBookSourceKind::CardDav,
                context: ContextKind::Work,
                name: "Keep".into(),
                enabled: true,
                url: "https://contacts.example.ch/keep".into(),
                username: Some("joe".into()),
            },
        ],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(
        config,
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
    )
    .expect("boot");
    hub.person_mail_index_mut().ingest_address_book(vec![
        AddressBookEntry {
            source_id: drop_id.into(),
            display_name: "Ada".into(),
            emails: vec!["ada@ch.example.com".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        },
        AddressBookEntry {
            source_id: keep_id.into(),
            display_name: "Ada".into(),
            emails: vec!["ada@ch.example.com".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        },
    ]);

    hub.arm_settings_source_removal(drop_id).expect("armed");
    hub.commit_settings_source_removal().expect("commit");

    assert_eq!(hub.person_mail_index().people().len(), 1);
    assert_eq!(
        hub.person_mail_index().people()[0].emails,
        vec!["ada@ch.example.com".to_string()]
    );
}

#[test]
fn committing_address_book_source_removal_drops_people_only_from_that_source() {
    use xbabel_core::{
        AccountId, AddressBookEntry, AddressBookSourceConfig, AddressBookSourceKind, ContextKind,
    };

    let account_id = AccountId("carddav:1".into());
    let drop_id = "ab-drop";
    let keep_id = "ab-keep";
    let config = HubConfig {
        address_book_sources: vec![
            AddressBookSourceConfig {
                id: drop_id.into(),
                account_id: account_id.clone(),
                kind: AddressBookSourceKind::CardDav,
                context: ContextKind::Work,
                name: "Drop".into(),
                enabled: true,
                url: "https://contacts.example.ch/drop".into(),
                username: Some("joe".into()),
            },
            AddressBookSourceConfig {
                id: keep_id.into(),
                account_id: account_id.clone(),
                kind: AddressBookSourceKind::CardDav,
                context: ContextKind::Work,
                name: "Keep".into(),
                enabled: true,
                url: "https://contacts.example.ch/keep".into(),
                username: Some("joe".into()),
            },
        ],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(
        config,
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
    )
    .expect("boot");
    hub.person_mail_index_mut().ingest_address_book(vec![
        AddressBookEntry {
            source_id: drop_id.into(),
            display_name: "Only Drop".into(),
            emails: vec!["only@ch.example.com".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        },
        AddressBookEntry {
            source_id: keep_id.into(),
            display_name: "Keeper".into(),
            emails: vec!["keep@ch.example.com".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        },
    ]);

    hub.arm_settings_source_removal(drop_id).expect("armed");
    hub.commit_settings_source_removal().expect("commit");

    let emails: Vec<_> = hub
        .person_mail_index()
        .people()
        .iter()
        .flat_map(|person| person.emails.iter().cloned())
        .collect();
    assert_eq!(emails, vec!["keep@ch.example.com".to_string()]);
}

#[test]
fn committing_address_book_source_removal_keeps_person_identified_by_remaining_mail() {
    use xbabel_core::{
        AccountId, AddressBookEntry, AddressBookSourceConfig, AddressBookSourceKind, ContextKind,
        MailMessage, MailSourceConfig, MailSourceKind,
    };

    let account_id = AccountId("google:1".into());
    let ab_id = "ab-drop";
    let mail_id = "mail-keep";
    let config = HubConfig {
        mail_sources: vec![MailSourceConfig {
            id: mail_id.into(),
            account_id: account_id.clone(),
            kind: MailSourceKind::Gmail,
            context: ContextKind::Work,
            name: "Postfach".into(),
            enabled: true,
            url: "gmail".into(),
            username: None,
            imap_port: None,
            invitation_calendar_id: None,
            invitation_scan: None,
            smtp_host: None,
        }],
        address_book_sources: vec![AddressBookSourceConfig {
            id: ab_id.into(),
            account_id: account_id.clone(),
            kind: AddressBookSourceKind::GooglePeople,
            context: ContextKind::Work,
            name: "Kontakte".into(),
            enabled: true,
            url: "people".into(),
            username: None,
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(
        config,
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
    )
    .expect("boot");
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: ab_id.into(),
            display_name: "Ada".into(),
            emails: vec!["ada@ch.example.com".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        }]);
    hub.person_mail_index_mut().ingest_mail(vec![MailMessage {
        id: "m-keep".into(),
        source_id: mail_id.into(),
        context: ContextKind::Work,
        subject: "Hallo".into(),
        snippet: "hi".into(),
        sent_at_epoch_secs: 1_700_000_000,
        from: vec!["ada@ch.example.com".into()],
        to: vec!["joe@ch.example.com".into()],
        cc: Vec::new(),
        bcc: Vec::new(),
        body: None,
        attachments: Vec::new(),
    }]);

    hub.arm_settings_source_removal(ab_id).expect("armed");
    hub.commit_settings_source_removal().expect("commit");

    assert!(
        hub.person_mail_index()
            .resolve_by_email("ada@ch.example.com")
            .is_some()
    );
}

#[test]
fn committing_mail_source_removal_drops_mail_only_person() {
    use xbabel_core::{AccountId, ContextKind, MailMessage, MailSourceConfig, MailSourceKind};

    let account_id = AccountId("imap:1".into());
    let mail_id = "mail-only";
    let config = HubConfig {
        mail_sources: vec![MailSourceConfig {
            id: mail_id.into(),
            account_id: account_id.clone(),
            kind: MailSourceKind::Imap,
            context: ContextKind::Work,
            name: "Postfach".into(),
            enabled: true,
            url: "imap.example.ch".into(),
            username: Some("joe".into()),
            imap_port: Some(993),
            invitation_calendar_id: None,
            invitation_scan: None,
            smtp_host: None,
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(
        config,
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
    )
    .expect("boot");
    hub.person_mail_index_mut()
        .ensure_person_for_email("Ada", "ada@ch.example.com");
    hub.person_mail_index_mut().ingest_mail(vec![MailMessage {
        id: "m-only".into(),
        source_id: mail_id.into(),
        context: ContextKind::Work,
        subject: "Nur hier".into(),
        snippet: "bye".into(),
        sent_at_epoch_secs: 1_700_000_000,
        from: vec!["ada@ch.example.com".into()],
        to: vec!["joe@ch.example.com".into()],
        cc: Vec::new(),
        bcc: Vec::new(),
        body: None,
        attachments: Vec::new(),
    }]);

    hub.arm_settings_source_removal(mail_id).expect("armed");
    hub.commit_settings_source_removal().expect("commit");

    assert!(hub.person_mail_index().people().is_empty());
}

#[test]
fn armed_source_removal_names_the_source_and_loss_of_local_stock() {
    use xbabel_core::{
        AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
    };
    use xbabel_store::AccountConfig;

    let account_id = AccountId("teams:org:1".into());
    let source_id = "src-teams-1";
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

    let question = hub.arm_settings_source_removal(source_id).expect("armed");
    assert_eq!(question.label, "Kalender");
    assert_eq!(
        question.prompt,
        "«Kalender»: der lokale Bestand dieser Quelle geht verloren."
    );

    hub.resolve_interface_language("en");
    let question = hub.settings_source_removal_question().expect("still armed");
    assert_eq!(
        question.prompt,
        "«Kalender»: the local stock of this source will go away."
    );
}

#[test]
fn toggling_or_recoloring_an_armed_source_does_not_disarm_removal() {
    use xbabel_core::{
        AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
    };
    use xbabel_store::AccountConfig;

    let account_id = AccountId("teams:org:1".into());
    let source_id = "src-teams-1";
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
    hub.arm_settings_source_removal(source_id).expect("armed");

    hub.toggle_calendar_source(source_id, false)
        .expect("toggle");
    hub.set_source_color(source_id, "#F59E0B").expect("color");

    let question = hub.settings_source_removal_question().expect("still armed");
    assert_eq!(question.source_id, source_id);
    assert!(!hub.config().calendar_sources[0].enabled);
    assert_eq!(hub.config().calendar_sources[0].color_hex, "#F59E0B");
}

#[test]
fn account_card_source_rows_expose_removal_for_calendar_mail_and_address_book() {
    use xbabel_core::{
        AccountId, AddressBookSourceConfig, AddressBookSourceKind, CalendarSourceConfig,
        CalendarSourceKind, ContextKind, MailSourceConfig, MailSourceKind, ProviderKind,
    };
    use xbabel_store::AccountConfig;

    let account_id = AccountId("acct:1".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: account_id.clone(),
            display_name: "Gemischt".into(),
            provider: ProviderKind::ExternalPlugin("caldav".into()),
            context: ContextKind::Work,
        }],
        calendar_sources: vec![CalendarSourceConfig {
            id: "cal-1".into(),
            account_id: account_id.clone(),
            kind: CalendarSourceKind::CalDav,
            context: ContextKind::Work,
            name: "Kalender".into(),
            color_hex: "#60A5FA".into(),
            enabled: true,
            writable: true,
            url: "https://cal.example.ch".into(),
            username: Some("joe".into()),
        }],
        mail_sources: vec![MailSourceConfig {
            id: "mail-1".into(),
            account_id: account_id.clone(),
            kind: MailSourceKind::Imap,
            context: ContextKind::Work,
            name: "Posteingang".into(),
            enabled: true,
            url: "imap.example.ch".into(),
            username: Some("joe".into()),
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
            url: "https://contacts.example.ch".into(),
            username: Some("joe".into()),
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(
        config,
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
    )
    .expect("boot");
    hub.select_settings_account(account_id.clone());
    let detail = hub.settings_account_detail().expect("detail");
    assert!(detail.calendar_sources[0].can_remove);
    assert!(detail.mail_sources[0].can_remove);
    assert!(detail.address_book_sources[0].can_remove);

    hub.arm_settings_source_removal("cal-1").expect("arm cal");
    let detail = hub.settings_account_detail().expect("armed cal");
    assert!(detail.calendar_sources[0].removal_armed);
    assert!(!detail.mail_sources[0].removal_armed);
}

#[test]
fn armed_last_source_removal_of_source_only_account_names_account_leaving_and_secrets() {
    use xbabel_core::{AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind};

    let account_id = AccountId("ics:orphan".into());
    let source_id = "cal-orphan";
    let config = HubConfig {
        calendar_sources: vec![CalendarSourceConfig {
            id: source_id.into(),
            account_id: account_id.clone(),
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
    let mut hub = HubController::boot(
        config,
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
    )
    .expect("boot");

    let question = hub.arm_settings_source_removal(source_id).expect("armed");
    assert_eq!(question.label, "Feiertage ZH");
    assert_eq!(
        question.prompt,
        "«Feiertage ZH»: der lokale Bestand dieser Quelle geht verloren. Das Konto «Feiertage ZH» verlässt die Liste und seine Geheimnisse gehen verloren."
    );

    hub.resolve_interface_language("en");
    let question = hub.settings_source_removal_question().expect("still armed");
    assert_eq!(
        question.prompt,
        "«Feiertage ZH»: the local stock of this source will go away. The Account «Feiertage ZH» leaves the list and its secrets go."
    );
}
