use super::*;

#[test]
fn settings_account_list_groups_configured_accounts_by_context() {
    use xbabel_core::{AccountId, ContextKind, ProviderKind};
    use xbabel_store::AccountConfig;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: AccountId("personal".into()),
                display_name: "Microsoft Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            },
            AccountConfig {
                id: AccountId("work".into()),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
        ],
        ..HubConfig::default()
    };
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    let groups = hub.settings_account_groups();
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].context, ContextKind::Work);
    assert_eq!(groups[0].accounts.len(), 1);
    assert_eq!(groups[0].accounts[0].account_id, AccountId("work".into()));
    assert_eq!(groups[0].accounts[0].title, "Example AG");
    assert_eq!(groups[1].context, ContextKind::Personal);
    assert_eq!(groups[1].accounts.len(), 1);
    assert_eq!(
        groups[1].accounts[0].account_id,
        AccountId("personal".into())
    );
    assert_eq!(groups[1].accounts[0].title, "Microsoft Privat");
}

#[test]
fn german_teams_org_row_localises_kind_label_and_capability_pills() {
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
    hub.resolve_interface_language("de");
    let row = hub
        .settings_account_groups()
        .into_iter()
        .flat_map(|group| group.accounts)
        .find(|row| row.account_id == AccountId("teams:org:1".into()))
        .expect("teams org row");
    assert_eq!(row.provider_kind_label, "Microsoft Teams · Organisation");
    assert_eq!(
        row.capability_tags,
        vec![
            "Chat".to_string(),
            "Kanal".to_string(),
            "Anruf".to_string(),
            "Präsenz".to_string(),
            "Kalender".to_string(),
            "Mail".to_string(),
            "Meeting".to_string(),
        ]
    );
}

#[test]
fn settings_account_list_follows_the_active_context_filter() {
    use xbabel_core::{AccountId, ContextFilter, ContextKind, ProviderKind};
    use xbabel_store::AccountConfig;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: AccountId("work".into()),
                display_name: "Work".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: AccountId("personal".into()),
                display_name: "Personal".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            },
        ],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.set_context_filter(ContextFilter::Work);
    let groups = hub.settings_account_groups();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].context, ContextKind::Work);
    assert_eq!(groups[0].accounts.len(), 1);
    assert_eq!(groups[0].accounts[0].account_id, AccountId("work".into()));
}

#[test]
fn committing_a_settings_account_label_shows_it_on_the_list_and_detail() {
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
    hub.select_settings_account(AccountId("teams:org:1".into()));
    hub.commit_settings_account_label(&AccountId("teams:org:1".into()), "UCC Pro")
        .expect("commit label");

    let listed = hub
        .settings_account_groups()
        .into_iter()
        .flat_map(|group| group.accounts)
        .find(|row| row.account_id == AccountId("teams:org:1".into()))
        .expect("list row");
    assert_eq!(listed.title, "UCC Pro");
    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(detail.title, "UCC Pro");
}

#[test]
fn committing_a_settings_account_label_leaves_the_provider_identity() {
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
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.select_settings_account(AccountId("teams:org:1".into()));
    hub.commit_settings_account_label(&AccountId("teams:org:1".into()), "UCC Pro")
        .expect("commit label");

    let listed = hub
        .settings_account_groups()
        .into_iter()
        .flat_map(|group| group.accounts)
        .find(|row| row.account_id == AccountId("teams:org:1".into()))
        .expect("list row");
    assert_eq!(listed.identity, "joe@example.com");
    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(detail.identity, "joe@example.com");
}

#[test]
fn committing_a_configuration_row_label_leaves_source_names() {
    use xbabel_core::{
        AccountId, AddressBookSourceConfig, AddressBookSourceKind, CalendarSourceConfig,
        CalendarSourceKind, ContextKind, MailSourceConfig, MailSourceKind, ProviderKind,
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
            id: "src-cal".into(),
            account_id: AccountId("teams:org:1".into()),
            kind: CalendarSourceKind::OutlookTeams,
            context: ContextKind::Work,
            name: "Kalender".into(),
            color_hex: "#60A5FA".into(),
            enabled: true,
            writable: true,
            url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
            username: Some("joe@example.com".into()),
        }],
        mail_sources: vec![MailSourceConfig {
            id: "src-mail".into(),
            account_id: AccountId("teams:org:1".into()),
            kind: MailSourceKind::GraphMail,
            context: ContextKind::Work,
            name: "Posteingang".into(),
            enabled: true,
            url: "https://graph.microsoft.com/v1.0/me/messages".into(),
            username: Some("joe@example.com".into()),
            imap_port: None,
            invitation_calendar_id: None,
            invitation_scan: None,
            smtp_host: None,
        }],
        address_book_sources: vec![AddressBookSourceConfig {
            id: "src-ab".into(),
            account_id: AccountId("teams:org:1".into()),
            kind: AddressBookSourceKind::GraphContacts,
            context: ContextKind::Work,
            name: "Kontakte".into(),
            enabled: true,
            url: "https://graph.microsoft.com/v1.0/me/contacts".into(),
            username: Some("joe@example.com".into()),
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.select_settings_account(AccountId("teams:org:1".into()));
    hub.commit_settings_account_label(&AccountId("teams:org:1".into()), "UCC Pro")
        .expect("commit label");

    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(detail.calendar_sources[0].name, "Kalender");
    assert_eq!(detail.mail_sources[0].name, "Posteingang");
    assert_eq!(detail.address_book_sources[0].name, "Kontakte");
}

#[test]
fn committing_a_source_only_row_label_changes_the_listed_name_only() {
    use xbabel_core::{
        AccountId, AddressBookSourceConfig, AddressBookSourceKind, CalendarSourceConfig,
        CalendarSourceKind, ContextKind, MailSourceConfig, MailSourceKind,
    };

    let store = SqliteHubStore::open_in_memory().expect("store");
    let account_id = AccountId("ics-orphan".into());
    let config = HubConfig {
        calendar_sources: vec![
            CalendarSourceConfig {
                id: "src-listed".into(),
                account_id: account_id.clone(),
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
                id: "src-sibling".into(),
                account_id: account_id.clone(),
                kind: CalendarSourceKind::IcsFeed,
                context: ContextKind::Personal,
                name: "Schulferien".into(),
                color_hex: "#64748B".into(),
                enabled: true,
                writable: false,
                url: "https://feiertage.ch/ferien.ics".into(),
                username: None,
            },
        ],
        mail_sources: vec![MailSourceConfig {
            id: "src-mail".into(),
            account_id: account_id.clone(),
            kind: MailSourceKind::Imap,
            context: ContextKind::Personal,
            name: "Postfach".into(),
            enabled: true,
            url: "imap.example.ch".into(),
            username: Some("joe".into()),
            imap_port: Some(993),
            invitation_calendar_id: None,
            invitation_scan: None,
            smtp_host: None,
        }],
        address_book_sources: vec![AddressBookSourceConfig {
            id: "src-ab".into(),
            account_id: account_id.clone(),
            kind: AddressBookSourceKind::CardDav,
            context: ContextKind::Personal,
            name: "Kontakte".into(),
            enabled: true,
            url: "https://contacts.example.ch".into(),
            username: Some("joe".into()),
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.select_settings_account(account_id.clone());
    hub.commit_settings_account_label(&account_id, "Kanton ZH")
        .expect("commit label");

    let listed = hub
        .settings_account_groups()
        .into_iter()
        .flat_map(|group| group.accounts)
        .find(|row| row.account_id == account_id)
        .expect("list row");
    assert_eq!(listed.title, "Kanton ZH");
    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(detail.title, "Kanton ZH");
    assert_eq!(detail.calendar_sources[0].name, "Kanton ZH");
    assert_eq!(detail.calendar_sources[1].name, "Schulferien");
    assert_eq!(detail.mail_sources[0].name, "Postfach");
    assert_eq!(detail.address_book_sources[0].name, "Kontakte");
}

#[test]
fn committing_a_blank_settings_account_label_keeps_the_previous_name() {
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
    hub.select_settings_account(AccountId("teams:org:1".into()));
    hub.commit_settings_account_label(&AccountId("teams:org:1".into()), "")
        .expect("refuse empty");
    hub.commit_settings_account_label(&AccountId("teams:org:1".into()), "  \t")
        .expect("refuse whitespace");

    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(detail.title, "Example AG");
    let listed = hub
        .settings_account_groups()
        .into_iter()
        .flat_map(|group| group.accounts)
        .find(|row| row.account_id == AccountId("teams:org:1".into()))
        .expect("list row");
    assert_eq!(listed.title, "Example AG");
}

#[test]
fn switching_an_account_context_updates_the_detail_card_immediately() {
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
    hub.select_settings_account(AccountId("teams:org:1".into()));

    hub.set_settings_account_context(&AccountId("teams:org:1".into()), ContextKind::Personal)
        .expect("switch context");

    let detail = hub.settings_account_detail().expect("detail");
    assert_eq!(detail.context, ContextKind::Personal);
    let groups = hub.settings_account_groups();
    assert!(
        groups
            .iter()
            .find(|group| group.context == ContextKind::Work)
            .is_none_or(|group| group.accounts.is_empty())
    );
    let personal = groups
        .iter()
        .find(|group| group.context == ContextKind::Personal)
        .expect("personal group");
    assert_eq!(personal.accounts.len(), 1);
    assert_eq!(
        personal.accounts[0].account_id,
        AccountId("teams:org:1".into())
    );
    assert_eq!(personal.accounts[0].context, ContextKind::Personal);
}

#[test]
fn switching_account_context_moves_every_backing_row() {
    use xbabel_core::{
        AccountId, AddressBookSourceConfig, AddressBookSourceKind, CalendarSourceConfig,
        CalendarSourceKind, ContextKind, MailSourceConfig, MailSourceKind, MatrixAccountConfig,
        PluginAccountConfig, ProviderKind, SipEndpointConfig, SipTransport, SlackAccountConfig,
        TalkAccountConfig,
    };
    use xbabel_store::AccountConfig;

    let account_id = AccountId("acct:1".into());
    let other_id = AccountId("acct:other".into());
    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: account_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: other_id.clone(),
                display_name: "Andere Firma".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
        ],
        calendar_sources: vec![
            CalendarSourceConfig {
                id: "cal-moved".into(),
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
                id: "cal-stays".into(),
                account_id: other_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Work,
                name: "Anderer Kalender".into(),
                color_hex: "#94A3B8".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                username: Some("other@ch.example.com".into()),
            },
        ],
        mail_sources: vec![MailSourceConfig {
            id: "mail-moved".into(),
            account_id: account_id.clone(),
            kind: MailSourceKind::GraphMail,
            context: ContextKind::Work,
            name: "Posteingang".into(),
            enabled: true,
            url: "https://graph.microsoft.com/v1.0/me/messages".into(),
            username: Some("joe@example.com".into()),
            imap_port: None,
            invitation_calendar_id: None,
            invitation_scan: None,
            smtp_host: None,
        }],
        address_book_sources: vec![AddressBookSourceConfig {
            id: "ab-moved".into(),
            account_id: account_id.clone(),
            kind: AddressBookSourceKind::GraphContacts,
            context: ContextKind::Work,
            name: "Kontakte".into(),
            enabled: true,
            url: "https://graph.microsoft.com/v1.0/me/contacts".into(),
            username: Some("joe@example.com".into()),
        }],
        sip_endpoints: vec![SipEndpointConfig {
            id: "sip-moved".into(),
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
            id: "matrix-moved".into(),
            account_id: account_id.clone(),
            context: ContextKind::Work,
            name: "Matrix".into(),
            enabled: true,
            homeserver_url: "https://matrix.example.ch".into(),
            user_id: "@joe:example.ch".into(),
            device_id: "XBL09".into(),
        }],
        slack_accounts: vec![SlackAccountConfig {
            id: "slack-moved".into(),
            account_id: account_id.clone(),
            context: ContextKind::Work,
            name: "Slack".into(),
            enabled: true,
            team_id: "T123".into(),
            team_name: "KMU-Hub".into(),
            user_id: "U123".into(),
        }],
        talk_accounts: vec![TalkAccountConfig {
            id: "talk-moved".into(),
            account_id: account_id.clone(),
            context: ContextKind::Work,
            name: "Talk".into(),
            enabled: true,
            base_url: "https://cloud.example.ch".into(),
            username: "joe".into(),
        }],
        plugin_accounts: vec![PluginAccountConfig {
            id: "plugin-moved".into(),
            account_id: account_id.clone(),
            context: ContextKind::Work,
            name: "Plugin".into(),
            enabled: true,
            command: "/usr/bin/true".into(),
            args: Vec::new(),
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.set_settings_account_context(&account_id, ContextKind::Personal)
        .expect("switch context");

    let config = hub.config();
    assert_eq!(
        config
            .calendar_sources
            .iter()
            .find(|source| source.id == "cal-moved")
            .expect("calendar")
            .context,
        ContextKind::Personal
    );
    assert_eq!(
        config
            .calendar_sources
            .iter()
            .find(|source| source.id == "cal-stays")
            .expect("other calendar")
            .context,
        ContextKind::Work
    );
    assert_eq!(
        config
            .mail_sources
            .iter()
            .find(|source| source.id == "mail-moved")
            .expect("mail")
            .context,
        ContextKind::Personal
    );
    assert_eq!(
        config
            .address_book_sources
            .iter()
            .find(|source| source.id == "ab-moved")
            .expect("address book")
            .context,
        ContextKind::Personal
    );
    assert_eq!(
        config
            .sip_endpoints
            .iter()
            .find(|endpoint| endpoint.id == "sip-moved")
            .expect("sip")
            .context,
        ContextKind::Personal
    );
    assert_eq!(
        config
            .matrix_accounts
            .iter()
            .find(|account| account.id == "matrix-moved")
            .expect("matrix")
            .context,
        ContextKind::Personal
    );
    assert_eq!(
        config
            .slack_accounts
            .iter()
            .find(|account| account.id == "slack-moved")
            .expect("slack")
            .context,
        ContextKind::Personal
    );
    assert_eq!(
        config
            .talk_accounts
            .iter()
            .find(|account| account.id == "talk-moved")
            .expect("talk")
            .context,
        ContextKind::Personal
    );
    assert_eq!(
        config
            .plugin_accounts
            .iter()
            .find(|account| account.id == "plugin-moved")
            .expect("plugin")
            .context,
        ContextKind::Personal
    );
    assert_eq!(
        config
            .accounts
            .iter()
            .find(|account| account.id == other_id)
            .expect("other account")
            .context,
        ContextKind::Work
    );
}

#[test]
fn switching_account_context_moves_stored_history_without_a_sync() {
    use xbabel_core::{
        AccountId, ChannelSummary, ContextFilter, ContextKind, ConversationKind,
        ConversationSummary, DraftProposal, DraftProposalKind, ProviderKind,
    };
    use xbabel_store::{AccountConfig, DraftStore, HubStore};

    let account_id = AccountId("teams:org:1".into());
    let other_id = AccountId("teams:org:other".into());
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: account_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: other_id.clone(),
                display_name: "Andere Firma".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
        ],
        ..HubConfig::default()
    };
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("hub.sqlite");
    {
        let mut store = SqliteHubStore::open(&path).expect("store");
        store
            .upsert_conversation(&ConversationSummary {
                id: "chat-ada".into(),
                account_id: account_id.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 1,
                latest_line: "Ship the hub".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            })
            .expect("seed conversation");
        store
            .upsert_conversation(&ConversationSummary {
                id: "chat-other".into(),
                account_id: other_id.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Other chat".into(),
                unread_count: 0,
                latest_line: "Stay put".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            })
            .expect("seed other conversation");
        store
            .upsert_channel(&ChannelSummary {
                id: "channel-ops".into(),
                account_id: account_id.clone(),
                title: "Ops".into(),
                unread_count: 2,
                latest_line: "Stand-up".into(),
                team_id: None,
                image: None,
            })
            .expect("seed channel");
        store
            .upsert_channel(&ChannelSummary {
                id: "channel-other".into(),
                account_id: other_id.clone(),
                title: "Other room".into(),
                unread_count: 0,
                latest_line: "Elsewhere".into(),
                team_id: None,
                image: None,
            })
            .expect("seed other channel");
        store
            .create_draft(&DraftProposal {
                id: "draft-moved".into(),
                kind: DraftProposalKind::ChatReply,
                context_id: ContextKind::Work,
                account_id: account_id.clone(),
                conversation_id: Some("chat-ada".into()),
                body: "Antwort an Ada".into(),
                event_id: None,
                title: None,
                start_epoch_secs: None,
                end_epoch_secs: None,
                description: None,
                location: None,
            })
            .expect("seed draft");
        store
            .create_draft(&DraftProposal {
                id: "draft-other".into(),
                kind: DraftProposalKind::ChatReply,
                context_id: ContextKind::Work,
                account_id: other_id.clone(),
                conversation_id: None,
                body: "Andere Antwort".into(),
                event_id: None,
                title: None,
                start_epoch_secs: None,
                end_epoch_secs: None,
                description: None,
                location: None,
            })
            .expect("seed other draft");
    }
    let store = SqliteHubStore::open(&path).expect("reopen store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.set_settings_account_context(&account_id, ContextKind::Personal)
        .expect("switch context");

    hub.set_context_filter(ContextFilter::Personal);
    let personal_chats: Vec<_> = hub
        .visible_conversations()
        .iter()
        .map(|chat| chat.title.as_str())
        .collect();
    assert_eq!(personal_chats, vec!["Ada Lovelace"]);
    assert_eq!(
        hub.visible_conversations()[0].context,
        ContextKind::Personal
    );
    assert_eq!(hub.visible_conversations()[0].latest_line, "Ship the hub");
    let personal_channels: Vec<_> = hub
        .visible_channels()
        .iter()
        .map(|channel| channel.title.as_str())
        .collect();
    assert_eq!(personal_channels, vec!["Ops"]);
    let personal_drafts = hub.list_drafts_for_active_context().expect("drafts");
    assert_eq!(
        personal_drafts
            .iter()
            .map(|draft| draft.id.as_str())
            .collect::<Vec<_>>(),
        vec!["draft-moved"]
    );

    hub.set_context_filter(ContextFilter::Work);
    let work_chats: Vec<_> = hub
        .visible_conversations()
        .iter()
        .map(|chat| chat.title.as_str())
        .collect();
    assert_eq!(work_chats, vec!["Other chat"]);
    let work_channels: Vec<_> = hub
        .visible_channels()
        .iter()
        .map(|channel| channel.title.as_str())
        .collect();
    assert_eq!(work_channels, vec!["Other room"]);
    let work_drafts = hub.list_drafts_for_active_context().expect("drafts");
    assert_eq!(
        work_drafts
            .iter()
            .map(|draft| draft.id.as_str())
            .collect::<Vec<_>>(),
        vec!["draft-other"]
    );
}

#[test]
fn switching_context_shows_backing_row_channels_under_the_new_context() {
    use xbabel_core::{
        AccountId, ChannelSummary, ContextFilter, ContextKind, MatrixAccountConfig,
        PluginAccountConfig, ProviderKind, SipEndpointConfig, SipTransport, SlackAccountConfig,
        TalkAccountConfig,
    };
    use xbabel_store::{AccountConfig, HubStore};

    let slack_id = AccountId("slack-only".into());
    let matrix_id = AccountId("matrix-only".into());
    let talk_id = AccountId("talk-only".into());
    let plugin_id = AccountId("plugin-only".into());
    let sip_id = AccountId("sip-only".into());
    let staying_id = AccountId("teams:org:stay".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: staying_id.clone(),
            display_name: "Bleibt AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        sip_endpoints: vec![SipEndpointConfig {
            id: "sip-only".into(),
            account_id: sip_id.clone(),
            context: ContextKind::Work,
            name: "SIP".into(),
            enabled: true,
            registrar: "sip.example.ch".into(),
            username: "4144".into(),
            transport: SipTransport::Udp,
            stun_url: None,
        }],
        matrix_accounts: vec![MatrixAccountConfig {
            id: "matrix-only".into(),
            account_id: matrix_id.clone(),
            context: ContextKind::Work,
            name: "Matrix".into(),
            enabled: true,
            homeserver_url: "https://matrix.example.ch".into(),
            user_id: "@joe:example.ch".into(),
            device_id: "XBL09".into(),
        }],
        slack_accounts: vec![SlackAccountConfig {
            id: "slack-only".into(),
            account_id: slack_id.clone(),
            context: ContextKind::Work,
            name: "Slack".into(),
            enabled: true,
            team_id: "T123".into(),
            team_name: "KMU-Hub".into(),
            user_id: "U123".into(),
        }],
        talk_accounts: vec![TalkAccountConfig {
            id: "talk-only".into(),
            account_id: talk_id.clone(),
            context: ContextKind::Work,
            name: "Talk".into(),
            enabled: true,
            base_url: "https://cloud.example.ch".into(),
            username: "joe".into(),
        }],
        plugin_accounts: vec![PluginAccountConfig {
            id: "plugin-only".into(),
            account_id: plugin_id.clone(),
            context: ContextKind::Work,
            name: "Plugin".into(),
            enabled: true,
            command: "/usr/bin/true".into(),
            args: Vec::new(),
        }],
        ..HubConfig::default()
    };
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    for (id, account_id, title) in [
        ("channel-slack", slack_id.clone(), "Slack"),
        ("channel-matrix", matrix_id.clone(), "Matrix"),
        ("channel-talk", talk_id.clone(), "Talk"),
        ("channel-plugin", plugin_id.clone(), "Plugin"),
        ("channel-sip", sip_id.clone(), "SIP"),
        ("channel-stay", staying_id.clone(), "Bleibt"),
    ] {
        store
            .upsert_channel(&ChannelSummary {
                id: id.into(),
                account_id,
                title: title.into(),
                unread_count: 0,
                latest_line: "Stand-up".into(),
                team_id: None,
                image: None,
            })
            .expect("seed channel");
    }
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    for account_id in [&slack_id, &matrix_id, &talk_id, &plugin_id, &sip_id] {
        hub.set_settings_account_context(account_id, ContextKind::Personal)
            .expect("switch context");
    }

    hub.set_context_filter(ContextFilter::Personal);
    let personal: Vec<_> = hub
        .visible_channels()
        .iter()
        .map(|channel| channel.title.as_str())
        .collect();
    assert_eq!(personal, vec!["Matrix", "Plugin", "SIP", "Slack", "Talk"]);

    hub.set_context_filter(ContextFilter::Work);
    let work: Vec<_> = hub
        .visible_channels()
        .iter()
        .map(|channel| channel.title.as_str())
        .collect();
    assert_eq!(work, vec!["Bleibt"]);
}

#[test]
fn switching_account_context_keeps_the_running_teams_session_wanted() {
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use xbabel_core::{ChromiumProfileLock, RecordingProcessSpawner};
    use xbabel_teams::TeamsAccountKind;
    use xbabel_teams::session::{TeamsLaunchMode, TeamsSessionManager};

    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.add_teams_account("Example AG", TeamsAccountKind::Org, ContextKind::Work)
        .expect("org");
    let profiles = tempfile::tempdir().expect("profiles");
    hub.attach_teams_runtime(TeamsSessionManager::with_runtime(
        profiles.path().to_path_buf(),
        Arc::new(Mutex::new(ChromiumProfileLock::default())),
        Box::new(spawn.clone()),
        Duration::ZERO,
    ));
    hub.open_hub(HubOpenMode::Interactive);
    hub.finish_teams_session_starts();

    let account_id = AccountId("teams:org:1".into());
    assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
    assert_eq!(
        hub.teams_runtime().launch_mode(&account_id),
        Some(TeamsLaunchMode::Headless)
    );
    let launches_before = spawn.commands().len();

    hub.set_settings_account_context(&account_id, ContextKind::Personal)
        .expect("switch context");

    assert_eq!(hub.session_use(&account_id), SessionUse::TeamsClient);
    assert_eq!(
        hub.teams_runtime().launch_mode(&account_id),
        Some(TeamsLaunchMode::Headless)
    );
    assert_eq!(
        spawn.commands().len(),
        launches_before,
        "a Context switch does not start or stop the Session"
    );
    let spec = hub
        .teams_session_specs()
        .into_iter()
        .find(|spec| spec.account_id == account_id)
        .expect("session still wanted");
    assert_eq!(spec.partition_name, "teams-org-1");
    assert_eq!(spec.context, ContextKind::Personal);
}
