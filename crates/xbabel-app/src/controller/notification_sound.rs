use super::*;

impl HubController {
    /// Hub-wide sound for an incoming Call and a new unread Conversation.
    /// A fresh Hub reports on.
    pub fn hub_notification_sound(&self) -> bool {
        self.config.notification_sound
    }

    /// Stores the Hub-wide sound switch immediately.
    /// The value that is already saved writes nothing.
    pub fn set_hub_notification_sound(&mut self, enabled: bool) -> Result<(), StoreError> {
        if self.config.notification_sound == enabled {
            return Ok(());
        }
        self.config.notification_sound = enabled;
        self.persist_config()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::SqliteHubStore;

    #[test]
    fn fresh_hub_reports_the_notification_sound_on() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
        assert!(hub.hub_notification_sound());
    }

    #[test]
    fn missing_stored_notification_sound_reports_on() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        std::fs::write(
            &path,
            r#"
default_jitsi_base_url = "https://meet.jit.si"

[work_quiet_hours]
enabled = true
active_start_hour = 8
active_end_hour = 18
"#,
        )
        .expect("write config without the sound switch");
        let config = xbabel_store::load_config(&path).expect("missing switch still loads");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        assert!(hub.hub_notification_sound());
    }

    #[test]
    fn unknown_stored_notification_sound_reports_on() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        std::fs::write(
            &path,
            r#"
default_jitsi_base_url = "https://meet.jit.si"
notification_sound = "banana"

[work_quiet_hours]
enabled = true
active_start_hour = 8
active_end_hour = 18
"#,
        )
        .expect("write config with an unknown sound switch");
        let config = xbabel_store::load_config(&path).expect("unknown switch still loads");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        assert!(hub.hub_notification_sound());
    }

    #[test]
    fn turning_the_notification_sound_off_stores_off() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.set_hub_notification_sound(false)
            .expect("store the sound switch off");
        assert!(!hub.hub_notification_sound());
        let reloaded = xbabel_store::load_config(&path).expect("reload stored switch");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(reloaded, Box::new(store)).expect("boot reloaded");
        assert!(!hub.hub_notification_sound());
    }

    #[test]
    fn turning_the_notification_sound_on_again_stores_on() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.set_hub_notification_sound(false).expect("store off");
        hub.set_hub_notification_sound(true)
            .expect("store on again");
        assert!(hub.hub_notification_sound());
        let reloaded = xbabel_store::load_config(&path).expect("reload stored switch");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let hub = HubController::boot(reloaded, Box::new(store)).expect("boot reloaded");
        assert!(hub.hub_notification_sound());
    }

    #[test]
    fn choosing_the_saved_notification_sound_writes_nothing() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path.clone()),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.set_hub_notification_sound(false).expect("store off");
        let mut stored = std::fs::read_to_string(&path).expect("read stored configuration");
        stored.push_str("# unchanged\n");
        std::fs::write(&path, &stored).expect("mark stored configuration");
        hub.set_hub_notification_sound(false)
            .expect("choose the saved sound switch");
        let after = std::fs::read_to_string(&path).expect("read configuration again");
        assert_eq!(after, stored);
    }

    #[test]
    fn notification_sound_off_silences_an_incoming_call() {
        use xbabel_core::{AccountId, ContextKind, ProviderKind};
        use xbabel_store::AccountConfig;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(
            HubConfig {
                accounts: vec![AccountConfig {
                    id: AccountId("teams-org".into()),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                }],
                ..HubConfig::default()
            },
            Box::new(store),
        )
        .expect("boot");
        hub.set_hub_notification_sound(false).expect("sound off");
        let alert = hub.receive_incoming_call(&AccountId("teams-org".into()), 12);
        assert!(hub.incoming_call_banner().is_some());
        assert!(!alert.sound);
    }

    #[test]
    fn notification_sound_off_silences_a_new_unread_conversation() {
        use xbabel_core::ConversationSummary;

        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store
            .upsert_conversation(&ConversationSummary {
                id: "19:ada@unq.gbl.spaces".into(),
                account_id: AccountId("teams-org".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            })
            .expect("store conversation");
        let mut hub = HubController::boot(
            HubConfig {
                accounts: vec![AccountConfig {
                    id: AccountId("teams-org".into()),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                }],
                ..HubConfig::default()
            },
            Box::new(store),
        )
        .expect("boot");
        hub.set_hub_notification_sound(false).expect("sound off");
        let alert = hub.note_new_message("19:ada@unq.gbl.spaces", 12);
        assert_eq!(hub.visible_conversations()[0].unread_count, 1);
        assert!(!alert.sound);
    }

    #[test]
    fn notification_sound_off_silences_a_live_unread_conversation() {
        use xbabel_teams::org_chat::TeamsOrgLibraryChat;

        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(
            HubConfig {
                accounts: vec![AccountConfig {
                    id: AccountId("teams-org".into()),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                }],
                ..HubConfig::default()
            },
            Box::new(store),
        )
        .expect("boot");
        hub.set_hub_notification_sound(false).expect("sound off");
        hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
            AccountId("teams-org".into()),
            vec![ConversationSummary {
                id: "19:ada@unq.gbl.spaces".into(),
                account_id: AccountId("teams-org".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 1,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        ));
        hub.refresh_live_inbox_at(12);
        let alerts = hub.take_message_alerts();
        assert_eq!(hub.visible_conversations()[0].unread_count, 1);
        assert!(alerts.iter().any(|alert| alert.badge));
        assert!(alerts.iter().all(|alert| !alert.sound));
    }

    #[test]
    fn notification_sound_on_still_lets_work_quiet_hours_silence_a_call() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(
            HubConfig {
                accounts: vec![AccountConfig {
                    id: AccountId("teams-org".into()),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                }],
                ..HubConfig::default()
            },
            Box::new(store),
        )
        .expect("boot");
        assert!(hub.hub_notification_sound());
        let alert = hub.receive_incoming_call(&AccountId("teams-org".into()), 22);
        assert!(hub.incoming_call_banner().is_some());
        assert!(!alert.sound);
    }

    #[test]
    fn notification_sound_on_still_sounds_a_call_inside_quiet_hours() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(
            HubConfig {
                accounts: vec![AccountConfig {
                    id: AccountId("teams-org".into()),
                    display_name: "Arbeit".into(),
                    provider: ProviderKind::TeamsOrg,
                    context: ContextKind::Work,
                }],
                ..HubConfig::default()
            },
            Box::new(store),
        )
        .expect("boot");
        let alert = hub.receive_incoming_call(&AccountId("teams-org".into()), 12);
        assert!(alert.sound);
    }

    #[test]
    fn notification_sound_on_lets_personal_quiet_hours_silence_a_conversation() {
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        store
            .upsert_conversation(&ConversationSummary {
                id: "19:mia@unq.gbl.spaces".into(),
                account_id: AccountId("teams-personal".into()),
                context: ContextKind::Personal,
                kind: ConversationKind::Direct,
                title: "Mia".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            })
            .expect("store conversation");
        let mut hub = HubController::boot(
            HubConfig {
                accounts: vec![AccountConfig {
                    id: AccountId("teams-personal".into()),
                    display_name: "Privat".into(),
                    provider: ProviderKind::TeamsPersonal,
                    context: ContextKind::Personal,
                }],
                ..HubConfig::default()
            },
            Box::new(store),
        )
        .expect("boot");
        hub.set_quiet_hours(ContextKind::Personal, true)
            .expect("personal quiet hours");
        let alert = hub.note_new_message("19:mia@unq.gbl.spaces", 22);
        assert_eq!(hub.visible_conversations()[0].unread_count, 1);
        assert!(!alert.sound);
    }

    #[test]
    fn changing_the_notification_sound_leaves_quiet_hours() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        let work = hub.config().work_quiet_hours.clone();
        let personal = hub.config().personal_quiet_hours.clone();
        hub.set_hub_notification_sound(false).expect("sound off");
        assert_eq!(hub.config().work_quiet_hours, work);
        assert_eq!(hub.config().personal_quiet_hours, personal);
    }

    #[test]
    fn changing_quiet_hours_leaves_the_notification_sound() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("config.toml");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(path),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.set_hub_notification_sound(false).expect("sound off");
        hub.set_quiet_hours(ContextKind::Work, false)
            .expect("quiet hours");
        assert!(!hub.hub_notification_sound());
    }

    #[test]
    fn a_hub_backup_restores_the_notification_sound() {
        let dir = tempfile::tempdir().expect("tempdir");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            Some(dir.path().join("config.toml")),
            Box::new(store),
            Box::new(xbabel_store::InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.set_hub_notification_sound(false)
            .expect("backup sound off");
        hub.create_hub_backup("Koffer", "correct horse", "correct horse")
            .expect("create");
        hub.set_hub_notification_sound(true).expect("live sound on");
        hub.begin_hub_backup_import_from_list("Koffer", "correct horse")
            .expect("unseal");
        hub.confirm_hub_backup_import().expect("confirm");
        assert!(!hub.hub_notification_sound());
    }
}
