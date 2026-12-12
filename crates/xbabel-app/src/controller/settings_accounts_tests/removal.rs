use super::*;

#[test]
fn arming_account_removal_leaves_the_account_its_secrets_sources_and_history() {
    use xbabel_core::{
        AccountId, CalendarSourceConfig, CalendarSourceKind, ChannelSummary, ContextKind,
        ConversationKind, ConversationSummary, DraftProposal, DraftProposalKind, ProviderKind,
    };
    use xbabel_store::{AccountConfig, DraftStore, HubStore};

    let account_id = AccountId("teams:org:1".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: account_id.clone(),
            display_name: "Example AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        calendar_sources: vec![CalendarSourceConfig {
            id: "src-teams-1".into(),
            account_id: account_id.clone(),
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
    let mut store = SqliteHubStore::open_in_memory().expect("store");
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
        .create_draft(&DraftProposal {
            id: "draft-stays".into(),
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
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.secrets_mut()
        .set_secret(&caldav_secret_key(&account_id), "app-password-stays")
        .expect("secret");

    let question = hub
        .arm_settings_account_removal(&account_id)
        .expect("armed");
    assert_eq!(question.account_id, account_id);

    assert_eq!(hub.config().accounts.len(), 1);
    assert_eq!(hub.config().accounts[0].display_name, "Example AG");
    assert_eq!(hub.config().calendar_sources.len(), 1);
    assert_eq!(hub.config().calendar_sources[0].id, "src-teams-1");
    assert_eq!(
        hub.secrets()
            .get_secret(&caldav_secret_key(&account_id))
            .expect("secret read")
            .as_deref(),
        Some("app-password-stays")
    );
    assert_eq!(
        hub.visible_conversations()
            .iter()
            .map(|chat| chat.title.as_str())
            .collect::<Vec<_>>(),
        vec!["Ada Lovelace"]
    );
    assert_eq!(
        hub.visible_channels()
            .iter()
            .map(|channel| channel.title.as_str())
            .collect::<Vec<_>>(),
        vec!["Ops"]
    );
    let drafts = hub.list_drafts_for_active_context().expect("drafts");
    assert_eq!(
        drafts
            .iter()
            .map(|draft| draft.id.as_str())
            .collect::<Vec<_>>(),
        vec!["draft-stays"]
    );
}

#[test]
fn armed_account_removal_names_the_hub_label_and_what_will_go_away() {
    use xbabel_core::{AccountId, ContextKind, ProviderKind};
    use xbabel_store::AccountConfig;

    let account_id = AccountId("teams:org:1".into());
    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: account_id.clone(),
            display_name: "Example AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let question = hub
        .arm_settings_account_removal(&account_id)
        .expect("armed");
    assert_eq!(question.label, "Example AG");
    assert_eq!(
        question.prompt,
        "«Example AG»: Quellen, Schlüsselbund-Geheimnisse und die lokale Historie dieses Kontos gehen verloren."
    );

    hub.resolve_interface_language("en");
    let question = hub
        .settings_account_removal_question()
        .expect("still armed");
    assert_eq!(question.label, "Example AG");
    assert_eq!(
        question.prompt,
        "«Example AG»: sources, keyring secrets, and the local history of this Account will go away."
    );
}

#[test]
fn armed_removal_replaces_delete_with_disconnect_and_cancel() {
    use xbabel_core::{AccountId, ContextKind, ProviderKind};
    use xbabel_store::AccountConfig;

    let account_id = AccountId("teams:org:1".into());
    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: account_id.clone(),
            display_name: "Example AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.select_settings_account(account_id.clone());
    let before = hub.settings_account_detail().expect("detail");
    assert!(before.actions.contains(&SettingsAccountAction::Remove));
    assert_eq!(
        hub.settings_account_action_label(SettingsAccountAction::Remove),
        "Konto löschen"
    );

    hub.arm_settings_account_removal(&account_id)
        .expect("armed");
    let armed = hub.settings_account_detail().expect("armed detail");
    assert!(!armed.actions.contains(&SettingsAccountAction::Remove));
    assert!(armed.actions.contains(&SettingsAccountAction::Disconnect));
    assert!(
        armed
            .actions
            .contains(&SettingsAccountAction::CancelRemoval)
    );
    assert_eq!(
        hub.settings_account_action_label(SettingsAccountAction::Disconnect),
        "Trennen"
    );
    assert_eq!(
        hub.settings_account_action_label(SettingsAccountAction::CancelRemoval),
        "Abbrechen"
    );

    hub.resolve_interface_language("en");
    let english = hub.settings_account_detail().expect("english detail");
    assert!(english.actions.contains(&SettingsAccountAction::Disconnect));
    assert!(
        english
            .actions
            .contains(&SettingsAccountAction::CancelRemoval)
    );
    assert_eq!(
        hub.settings_account_action_label(SettingsAccountAction::Disconnect),
        "Disconnect"
    );
    assert_eq!(
        hub.settings_account_action_label(SettingsAccountAction::CancelRemoval),
        "Cancel"
    );
    assert_eq!(
        hub.settings_account_action_label(SettingsAccountAction::Remove),
        "Delete account"
    );
}

#[test]
fn another_accounts_card_does_not_show_the_armed_removal_question() {
    use xbabel_core::{AccountId, ContextKind, ProviderKind};
    use xbabel_store::AccountConfig;

    let armed_id = AccountId("teams:org:1".into());
    let other_id = AccountId("teams:org:2".into());
    let store = SqliteHubStore::open_in_memory().expect("store");
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: armed_id.clone(),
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
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.select_settings_account(armed_id.clone());
    hub.arm_settings_account_removal(&armed_id).expect("armed");

    hub.select_settings_account(other_id.clone());
    assert!(hub.settings_account_removal_question().is_none());
    let other = hub.settings_account_detail().expect("other detail");
    assert_eq!(other.account_id, other_id);
    assert!(other.actions.contains(&SettingsAccountAction::Remove));
    assert!(!other.actions.contains(&SettingsAccountAction::Disconnect));
    assert!(
        !other
            .actions
            .contains(&SettingsAccountAction::CancelRemoval)
    );
    assert_eq!(
        hub.settings_account_action_label(SettingsAccountAction::Remove),
        "Konto löschen"
    );

    hub.select_settings_account(armed_id.clone());
    let question = hub
        .settings_account_removal_question()
        .expect("question stays on the armed card");
    assert_eq!(question.account_id, armed_id);
    assert_eq!(question.label, "Example AG");
    let armed = hub.settings_account_detail().expect("armed detail");
    assert!(armed.actions.contains(&SettingsAccountAction::Disconnect));
    assert!(
        armed
            .actions
            .contains(&SettingsAccountAction::CancelRemoval)
    );
    assert!(!armed.actions.contains(&SettingsAccountAction::Remove));
    assert_eq!(
        hub.settings_account_action_label(SettingsAccountAction::Disconnect),
        "Trennen"
    );
    assert_eq!(
        hub.settings_account_action_label(SettingsAccountAction::CancelRemoval),
        "Abbrechen"
    );
}

#[test]
fn cancelling_account_removal_clears_the_question_and_keeps_the_account() {
    use xbabel_core::{
        AccountId, CalendarSourceConfig, CalendarSourceKind, ChannelSummary, ContextKind,
        ConversationKind, ConversationSummary, DraftProposal, DraftProposalKind, ProviderKind,
    };
    use xbabel_store::{AccountConfig, DraftStore, HubStore};

    let account_id = AccountId("teams:org:1".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: account_id.clone(),
            display_name: "Example AG".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        calendar_sources: vec![CalendarSourceConfig {
            id: "src-teams-1".into(),
            account_id: account_id.clone(),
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
    let mut store = SqliteHubStore::open_in_memory().expect("store");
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
        .upsert_channel(&ChannelSummary {
            id: "channel-ops".into(),
            account_id: account_id.clone(),
            title: "Ops".into(),
            unread_count: 1,
            latest_line: "Stand-up".into(),
            team_id: None,
            image: None,
        })
        .expect("seed channel");
    store
        .create_draft(&DraftProposal {
            id: "draft-stays".into(),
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
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.secrets_mut()
        .set_secret(&caldav_secret_key(&account_id), "app-password-stays")
        .expect("secret");
    hub.select_settings_account(account_id.clone());
    hub.arm_settings_account_removal(&account_id)
        .expect("armed");

    hub.cancel_settings_account_removal();

    assert!(hub.settings_account_removal_question().is_none());
    let detail = hub.settings_account_detail().expect("detail");
    assert!(detail.actions.contains(&SettingsAccountAction::Remove));
    assert!(!detail.actions.contains(&SettingsAccountAction::Disconnect));
    assert_eq!(hub.config().accounts[0].display_name, "Example AG");
    assert_eq!(hub.config().calendar_sources[0].id, "src-teams-1");
    assert_eq!(
        hub.secrets()
            .get_secret(&caldav_secret_key(&account_id))
            .expect("secret read")
            .as_deref(),
        Some("app-password-stays")
    );
    assert_eq!(hub.visible_conversations()[0].title, "Ada Lovelace");
    assert_eq!(hub.visible_channels()[0].title, "Ops");
    assert_eq!(
        hub.list_drafts_for_active_context()
            .expect("drafts")
            .iter()
            .map(|draft| draft.id.as_str())
            .collect::<Vec<_>>(),
        vec!["draft-stays"]
    );
}

#[test]
fn disconnecting_removes_a_configured_account_and_a_source_only_account() {
    use xbabel_core::{
        AccountId, AddressBookSourceConfig, AddressBookSourceKind, CalendarSourceConfig,
        CalendarSourceKind, ChannelSummary, ContextKind, ConversationKind, ConversationSummary,
        DraftProposal, DraftProposalKind, MailSourceConfig, MailSourceKind, MatrixAccountConfig,
        PluginAccountConfig, ProviderKind, SipEndpointConfig, SipTransport, SlackAccountConfig,
        TalkAccountConfig,
    };
    use xbabel_store::{AccountConfig, DraftStore, HubStore};

    let full_id = AccountId("acct:full".into());
    let orphan_id = AccountId("ics-orphan".into());
    let keep_id = AccountId("acct:keep".into());
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: full_id.clone(),
                display_name: "Example AG".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: keep_id.clone(),
                display_name: "Andere Firma".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Personal,
            },
        ],
        calendar_sources: vec![
            CalendarSourceConfig {
                id: "cal-full".into(),
                account_id: full_id.clone(),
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
                id: "cal-orphan".into(),
                account_id: orphan_id.clone(),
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
                id: "cal-keep".into(),
                account_id: keep_id.clone(),
                kind: CalendarSourceKind::OutlookTeams,
                context: ContextKind::Personal,
                name: "Anderer Kalender".into(),
                color_hex: "#94A3B8".into(),
                enabled: true,
                writable: true,
                url: "https://graph.microsoft.com/v1.0/me/calendar".into(),
                username: Some("other@ch.example.com".into()),
            },
        ],
        mail_sources: vec![MailSourceConfig {
            id: "mail-full".into(),
            account_id: full_id.clone(),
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
            id: "ab-full".into(),
            account_id: full_id.clone(),
            kind: AddressBookSourceKind::CardDav,
            context: ContextKind::Work,
            name: "Kontakte".into(),
            enabled: true,
            url: "https://contacts.example.ch".into(),
            username: Some("joe".into()),
        }],
        sip_endpoints: vec![SipEndpointConfig {
            id: "sip-full".into(),
            account_id: full_id.clone(),
            context: ContextKind::Work,
            name: "Büro".into(),
            enabled: true,
            registrar: "sip.example.ch".into(),
            username: "4144".into(),
            transport: SipTransport::Udp,
            stun_url: None,
        }],
        matrix_accounts: vec![MatrixAccountConfig {
            id: "matrix-full".into(),
            account_id: full_id.clone(),
            context: ContextKind::Work,
            name: "Matrix".into(),
            enabled: true,
            homeserver_url: "https://matrix.example.ch".into(),
            user_id: "@joe:example.ch".into(),
            device_id: "XBL09".into(),
        }],
        slack_accounts: vec![SlackAccountConfig {
            id: "slack-full".into(),
            account_id: full_id.clone(),
            context: ContextKind::Work,
            name: "Slack".into(),
            enabled: true,
            team_id: "T123".into(),
            team_name: "KMU-Hub".into(),
            user_id: "U123".into(),
        }],
        talk_accounts: vec![TalkAccountConfig {
            id: "talk-full".into(),
            account_id: full_id.clone(),
            context: ContextKind::Work,
            name: "Talk".into(),
            enabled: true,
            base_url: "https://cloud.example.ch".into(),
            username: "joe".into(),
        }],
        plugin_accounts: vec![PluginAccountConfig {
            id: "plugin-full".into(),
            account_id: full_id.clone(),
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
        ("chat-full", full_id.clone(), "Full chat"),
        ("chat-orphan", orphan_id.clone(), "Orphan chat"),
        ("chat-keep", keep_id.clone(), "Keep chat"),
    ] {
        store
            .upsert_conversation(&ConversationSummary {
                id: id.into(),
                account_id,
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: title.into(),
                unread_count: 0,
                latest_line: "line".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            })
            .expect("seed conversation");
    }
    for (id, account_id, title) in [
        ("channel-full", full_id.clone(), "Full channel"),
        ("channel-keep", keep_id.clone(), "Keep channel"),
    ] {
        store
            .upsert_channel(&ChannelSummary {
                id: id.into(),
                account_id,
                title: title.into(),
                unread_count: 0,
                latest_line: "line".into(),
                team_id: None,
                image: None,
            })
            .expect("seed channel");
    }
    for (id, account_id) in [
        ("draft-full", full_id.clone()),
        ("draft-orphan", orphan_id.clone()),
        ("draft-keep", keep_id.clone()),
    ] {
        store
            .create_draft(&DraftProposal {
                id: id.into(),
                kind: DraftProposalKind::ChatReply,
                context_id: ContextKind::Work,
                account_id,
                conversation_id: None,
                body: "Entwurf".into(),
                event_id: None,
                title: None,
                start_epoch_secs: None,
                end_epoch_secs: None,
                description: None,
                location: None,
            })
            .expect("seed draft");
    }
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let secret_keys = [
        caldav_secret_key(&full_id),
        imap_secret_key(&full_id, "mail-full"),
        carddav_secret_key(&full_id, "ab-full"),
        sip_secret_key(&full_id, "sip-full"),
        matrix_secret_key(&full_id, "matrix-full"),
        slack_secret_key(&full_id, "slack-full"),
        talk_secret_key(&full_id, "talk-full"),
        caldav_secret_key(&orphan_id),
        google_secret_key(&keep_id),
    ];
    for key in &secret_keys {
        hub.secrets_mut()
            .set_secret(key, "secret-stays-until-disconnect")
            .expect("secret");
    }

    hub.arm_settings_account_removal(&full_id)
        .expect("arm full");
    hub.commit_settings_account_removal()
        .expect("disconnect full");
    assert!(hub.settings_account_removal_question().is_none());
    let config = hub.config();
    assert!(config.accounts.iter().all(|account| account.id != full_id));
    assert!(config.accounts.iter().any(|account| account.id == keep_id));
    assert!(
        config
            .calendar_sources
            .iter()
            .all(|source| source.id != "cal-full")
    );
    assert!(
        config
            .calendar_sources
            .iter()
            .any(|source| source.id == "cal-orphan")
    );
    assert!(
        config
            .calendar_sources
            .iter()
            .any(|source| source.id == "cal-keep")
    );
    assert!(config.mail_sources.is_empty());
    assert!(config.address_book_sources.is_empty());
    assert!(config.sip_endpoints.is_empty());
    assert!(config.matrix_accounts.is_empty());
    assert!(config.slack_accounts.is_empty());
    assert!(config.talk_accounts.is_empty());
    assert!(config.plugin_accounts.is_empty());
    for key in &secret_keys[..7] {
        assert_eq!(
            hub.secrets().get_secret(key).expect("secret read"),
            None,
            "{key}"
        );
    }
    assert!(
        hub.secrets()
            .get_secret(&secret_keys[7])
            .expect("orphan secret")
            .is_some()
    );
    assert!(
        hub.secrets()
            .get_secret(&secret_keys[8])
            .expect("keep secret")
            .is_some()
    );
    assert_eq!(
        hub.visible_conversations()
            .iter()
            .map(|chat| chat.title.as_str())
            .collect::<Vec<_>>(),
        vec!["Keep chat", "Orphan chat"]
    );
    assert_eq!(
        hub.visible_channels()
            .iter()
            .map(|channel| channel.title.as_str())
            .collect::<Vec<_>>(),
        vec!["Keep channel"]
    );
    assert_eq!(
        hub.list_drafts_for_active_context()
            .expect("drafts")
            .iter()
            .map(|draft| draft.id.as_str())
            .collect::<Vec<_>>(),
        vec!["draft-keep", "draft-orphan"]
    );

    hub.arm_settings_account_removal(&orphan_id)
        .expect("arm orphan");
    hub.commit_settings_account_removal()
        .expect("disconnect orphan");
    let config = hub.config();
    assert!(
        config
            .accounts
            .iter()
            .all(|account| account.id != orphan_id)
    );
    assert_eq!(config.accounts.len(), 1);
    assert_eq!(config.accounts[0].id, keep_id);
    assert_eq!(config.calendar_sources.len(), 1);
    assert_eq!(config.calendar_sources[0].id, "cal-keep");
    assert_eq!(
        hub.secrets()
            .get_secret(&secret_keys[7])
            .expect("orphan secret"),
        None
    );
    assert!(
        hub.secrets()
            .get_secret(&secret_keys[8])
            .expect("keep secret")
            .is_some()
    );
    assert_eq!(
        hub.visible_conversations()
            .iter()
            .map(|chat| chat.title.as_str())
            .collect::<Vec<_>>(),
        vec!["Keep chat"]
    );
    assert_eq!(
        hub.list_drafts_for_active_context()
            .expect("drafts")
            .iter()
            .map(|draft| draft.id.as_str())
            .collect::<Vec<_>>(),
        vec!["draft-keep"]
    );
}

#[test]
fn arming_calendar_source_removal_deletes_nothing() {
    use xbabel_core::{
        AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, ProviderKind,
        UnifiedEvent,
    };
    use xbabel_store::{AccountConfig, HubStore};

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
            username: Some("joe@example.com".into()),
        }],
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

    let question = hub.arm_settings_source_removal(source_id).expect("armed");
    assert_eq!(question.source_id, source_id);
    assert_eq!(question.label, "Kalender");

    assert_eq!(hub.config().calendar_sources.len(), 1);
    assert_eq!(hub.config().accounts.len(), 1);
    assert_eq!(
        hub.secrets()
            .get_secret(&xbabel_core::outlook_graph_secret_key(&account_id))
            .expect("secret read")
            .as_deref(),
        Some("graph-token-stays")
    );
    assert_eq!(hub.visible_events().len(), 1);
    assert_eq!(hub.visible_events()[0].id, "ev-only");
}

#[test]
fn switched_off_calendar_source_can_be_armed_for_removal() {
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
        ..HubConfig::default()
    };
    let mut hub = HubController::boot(
        config,
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
    )
    .expect("boot");

    let question = hub.arm_settings_source_removal(source_id).expect("armed");
    assert_eq!(question.source_id, source_id);
    assert!(!hub.config().calendar_sources[0].enabled);
}

#[test]
fn read_only_calendar_source_can_be_armed_for_removal() {
    use xbabel_core::{AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind};

    let account_id = AccountId("ics:1".into());
    let source_id = "src-ics";
    let config = HubConfig {
        calendar_sources: vec![CalendarSourceConfig {
            id: source_id.into(),
            account_id: account_id.clone(),
            kind: CalendarSourceKind::IcsFeed,
            context: ContextKind::Work,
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
    assert_eq!(question.source_id, source_id);
    assert!(!hub.config().calendar_sources[0].writable);
}

#[test]
fn arming_mail_source_removal_deletes_nothing() {
    use xbabel_core::{AccountId, ContextKind, MailSourceConfig, MailSourceKind};

    let account_id = AccountId("imap:1".into());
    let source_id = "mail-1";
    let config = HubConfig {
        mail_sources: vec![MailSourceConfig {
            id: source_id.into(),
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
        .set_secret(&imap_secret_key(&account_id, source_id), "imap-secret")
        .expect("secret");

    let question = hub.arm_settings_source_removal(source_id).expect("armed");
    assert_eq!(question.source_id, source_id);
    assert_eq!(question.kind, SettingsSourceKind::Mail);
    assert_eq!(hub.config().mail_sources.len(), 1);
    assert_eq!(
        hub.secrets()
            .get_secret(&imap_secret_key(&account_id, source_id))
            .expect("secret read")
            .as_deref(),
        Some("imap-secret")
    );
}

#[test]
fn arming_address_book_source_removal_deletes_nothing() {
    use xbabel_core::{AccountId, AddressBookSourceConfig, AddressBookSourceKind, ContextKind};

    let account_id = AccountId("carddav:1".into());
    let source_id = "ab-1";
    let config = HubConfig {
        address_book_sources: vec![AddressBookSourceConfig {
            id: source_id.into(),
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
    hub.secrets_mut()
        .set_secret(
            &carddav_secret_key(&account_id, source_id),
            "carddav-secret",
        )
        .expect("secret");

    let question = hub.arm_settings_source_removal(source_id).expect("armed");
    assert_eq!(question.source_id, source_id);
    assert_eq!(question.kind, SettingsSourceKind::AddressBook);
    assert_eq!(hub.config().address_book_sources.len(), 1);
    assert_eq!(
        hub.secrets()
            .get_secret(&carddav_secret_key(&account_id, source_id))
            .expect("secret read")
            .as_deref(),
        Some("carddav-secret")
    );
}
