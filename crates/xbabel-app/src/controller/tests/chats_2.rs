use super::*;

#[test]
fn org_library_chat_summaries_appear_from_cache_at_boot() {
    use xbabel_core::{ConversationKind, ConversationSummary, SessionHealth};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let config = dual_teams_hub_config();
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("hub.sqlite");
    let store = SqliteHubStore::open(&path).expect("open store");
    let mut hub = HubController::boot(config.clone(), Box::new(store)).expect("boot");
    hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
        AccountId("teams-org".into()),
        vec![ConversationSummary {
            id: "19:ada_me@unq.gbl.spaces".into(),
            account_id: AccountId("teams-org".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 2,
            latest_line: "Ship the hub".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }],
    ));
    hub.attach_chat_provider(Box::new(FakeChat {
        account_id: AccountId("teams-personal".into()),
        health: SessionHealth::Connected,
        conversations: Ok(vec![ConversationSummary {
            id: "chat-family".into(),
            account_id: AccountId("teams-personal".into()),
            context: ContextKind::Personal,
            kind: ConversationKind::Group,
            title: "Family".into(),
            unread_count: 0,
            latest_line: "Dinner?".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }]),
        messages: Ok(Vec::new()),
        send_error: None,
    }));
    hub.refresh_live_inbox();
    drop(hub);

    let store = SqliteHubStore::open(&path).expect("reopen store");
    let hub = HubController::boot(config, Box::new(store)).expect("reboot");
    assert_eq!(
        hub.visible_conversations()
            .iter()
            .map(|chat| chat.title.as_str())
            .collect::<Vec<_>>(),
        vec!["Ada Lovelace", "Family"],
        "Org library summaries appear from cache at boot"
    );
}

#[test]
fn hub_opens_org_channel_and_sends_text() {
    use xbabel_core::{ChannelSummary, ChatLine, ConversationKind, ConversationSummary};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("teams-org".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected_with_channels(
            AccountId("teams-org".into()),
            vec![ConversationSummary {
                id: "19:ada_me@unq.gbl.spaces".into(),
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
            }],
            vec![ChannelSummary {
                id: "19:channel-general@thread.tacv2".into(),
                account_id: AccountId("teams-org".into()),
                title: "General".into(),
                unread_count: 1,
                latest_line: "notes".into(),
                team_id: None,
                image: None,
            }],
        )
        .with_conversation_messages(
            "19:channel-general@thread.tacv2",
            vec![ChatLine::plain("8000", "notes")],
            8000,
        ),
    );
    hub.refresh_live_inbox();

    hub.open_channel("19:channel-general@thread.tacv2")
        .expect("Hub opens Channel posts");
    hub.settle_open_history();
    assert_eq!(
        hub.open_thread()
            .map(|thread| thread.lines[0].body.as_str()),
        Some("notes")
    );
    hub.send_channel_text("19:channel-general@thread.tacv2", "reply")
        .expect("Hub sends in Channel");
    assert_eq!(
        hub.open_thread()
            .map(|thread| thread.lines.last().map(|line| line.body.as_str())),
        Some(Some("reply"))
    );
}

#[test]
fn hub_load_more_keeps_an_org_chat_whose_id_the_personal_account_also_has() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(PagedChat {
        account_id: AccountId("teams-personal".into()),
        pages: vec![vec![archive_summary(
            "teams-personal",
            ContextKind::Personal,
            "48:notes",
            "Privat",
            ConversationKind::Direct,
        )]],
        channels: Vec::new(),
        older_error: None,
        sync_older_pages: false,
        released: std::sync::atomic::AtomicU32::new(1),
        walk: WalkAtOnce::default(),
    }));
    hub.attach_chat_provider(Box::new(PagedChat {
        account_id: AccountId("teams-org".into()),
        pages: vec![
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:archive-1@unq.gbl.spaces",
                "Archive 1",
                ConversationKind::Direct,
            )],
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "48:notes",
                "Arbeit",
                ConversationKind::Direct,
            )],
        ],
        channels: Vec::new(),
        older_error: None,
        sync_older_pages: false,
        released: std::sync::atomic::AtomicU32::new(1),
        walk: WalkAtOnce::default(),
    }));
    hub.refresh_live_inbox();

    hub.load_more_conversations();

    assert!(visible_titles(&hub).contains(&"Arbeit".to_string()));
}

#[test]
fn hub_shows_older_chats_loading_without_a_page_number() {
    struct WalkingChat {
        account_id: AccountId,
    }

    impl ChatProvider for WalkingChat {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn session_health(&self) -> SessionHealth {
            SessionHealth::Connected
        }

        fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            Ok(vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:archive-1@unq.gbl.spaces",
                "Archive 1",
                ConversationKind::Direct,
            )])
        }

        fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            self.list_conversations()
        }

        fn syncs_older_conversation_pages(&self) -> bool {
            true
        }

        fn has_older_conversations(&self) -> bool {
            true
        }

        fn load_more_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            Ok(vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:archive-2@unq.gbl.spaces",
                "Archive 2",
                ConversationKind::Direct,
            )])
        }

        fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
            Ok(Vec::new())
        }

        fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(WalkingChat {
        account_id: AccountId("teams-org".into()),
    }));
    hub.refresh_live_inbox();

    assert_eq!(
        hub.older_chats_label(),
        Some("Ältere Chats werden geladen…")
    );
    assert_eq!(hub.load_more_conversations_label(), None);
}

#[test]
fn hub_keeps_loading_older_chats_while_the_background_walk_runs() {
    use std::sync::atomic::{AtomicU32, Ordering};

    struct WalkingChat {
        account_id: AccountId,
        released: AtomicU32,
    }

    impl ChatProvider for WalkingChat {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn session_health(&self) -> SessionHealth {
            SessionHealth::Connected
        }

        fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            Ok(vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:archive-1@unq.gbl.spaces",
                "Archive 1",
                ConversationKind::Direct,
            )])
        }

        fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            self.list_conversations()
        }

        fn syncs_older_conversation_pages(&self) -> bool {
            true
        }

        fn has_older_conversations(&self) -> bool {
            self.released.load(Ordering::Acquire) < 2
        }

        fn load_more_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            let step = self.released.fetch_add(1, Ordering::AcqRel);
            let (id, title) = if step == 0 {
                ("19:archive-2@unq.gbl.spaces", "Archive 2")
            } else {
                ("19:archive-3@unq.gbl.spaces", "Archive 3")
            };
            Ok(vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                id,
                title,
                ConversationKind::Direct,
            )])
        }

        fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
            Ok(Vec::new())
        }

        fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        /// The walk has started and not finished.
        fn begin_background_archive_walk(&self, _: xbabel_core::ArchiveWalkReach) -> bool {
            true
        }

        fn background_archive_walk_pending(&self) -> bool {
            true
        }
    }

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(WalkingChat {
        account_id: AccountId("teams-org".into()),
        released: AtomicU32::new(0),
    }));
    hub.refresh_live_inbox();
    hub.ask_conversation_list();

    assert_eq!(visible_titles(&hub), vec!["Archive 1".to_string()]);
    assert_eq!(
        hub.older_chats_label(),
        Some("Ältere Chats werden geladen…")
    );
}

#[test]
fn hub_open_channel_shows_the_stream_without_a_page_number() {
    struct ChannelChat {
        account_id: AccountId,
    }

    impl ChatProvider for ChannelChat {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn session_health(&self) -> SessionHealth {
            SessionHealth::Connected
        }

        fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            Ok(Vec::new())
        }

        fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
            Ok(vec![ChatLine::plain("newest", "newest only")])
        }

        fn open_stream(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
            Ok(vec![
                ChatLine::plain("earlier", "earlier line"),
                ChatLine::plain("newest", "newest line"),
            ])
        }

        fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }
    }

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    let account = AccountId("teams-org".into());
    hub.cached_channels.push(xbabel_core::ChannelSummary {
        id: "ops".into(),
        account_id: account.clone(),
        title: "Ops".into(),
        unread_count: 0,
        latest_line: String::new(),
        team_id: None,
        image: None,
    });
    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(
        ChannelChat {
            account_id: account.clone(),
        },
    )));
    hub.mark_session_teams_client(&account);
    hub.open_channel("ops").expect("open Channel");
    hub.settle_open_history();

    let lines = hub
        .open_thread()
        .expect("open stream")
        .lines
        .iter()
        .map(|line| line.body.as_str())
        .collect::<Vec<_>>();
    assert_eq!(lines, vec!["earlier line", "newest line"]);
}

#[test]
fn hub_refresh_keeps_older_org_chats_after_the_walk_finished() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(PagedChat {
        account_id: AccountId("teams-org".into()),
        pages: vec![
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:archive-1@unq.gbl.spaces",
                "Archive 1",
                ConversationKind::Direct,
            )],
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:archive-2@unq.gbl.spaces",
                "Archive 2",
                ConversationKind::Direct,
            )],
        ],
        channels: Vec::new(),
        older_error: None,
        sync_older_pages: true,
        released: std::sync::atomic::AtomicU32::new(1),
        walk: WalkAtOnce::default(),
    }));
    hub.refresh_live_inbox();
    hub.continue_older_conversations();
    hub.refresh_live_inbox();

    assert_eq!(
        visible_titles(&hub),
        vec!["Archive 1".to_string(), "Archive 2".to_string()]
    );
    assert_eq!(hub.older_chats_label(), None);
}

#[test]
fn hub_reboot_keeps_older_org_chats_after_the_archive_walk_finished() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("hub.sqlite");
    let pages = vec![
        vec![archive_summary(
            "teams-org",
            ContextKind::Work,
            "19:archive-1@unq.gbl.spaces",
            "Archive 1",
            ConversationKind::Direct,
        )],
        vec![archive_summary(
            "teams-org",
            ContextKind::Work,
            "19:archive-2@unq.gbl.spaces",
            "Archive 2",
            ConversationKind::Direct,
        )],
    ];
    {
        let store = SqliteHubStore::open(&path).expect("store");
        let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
        hub.attach_chat_provider(Box::new(PagedChat {
            account_id: AccountId("teams-org".into()),
            pages: pages.clone(),
            channels: Vec::new(),
            older_error: None,
            sync_older_pages: true,
            released: std::sync::atomic::AtomicU32::new(1),
            walk: WalkAtOnce::default(),
        }));
        hub.refresh_live_inbox();
        hub.continue_older_conversations();
    }
    let store = SqliteHubStore::open(&path).expect("reopen");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("reboot");
    hub.attach_chat_provider(Box::new(PagedChat {
        account_id: AccountId("teams-org".into()),
        pages,
        channels: Vec::new(),
        older_error: None,
        sync_older_pages: true,
        released: std::sync::atomic::AtomicU32::new(1),
        walk: WalkAtOnce::default(),
    }));
    hub.refresh_live_inbox();

    assert_eq!(
        visible_titles(&hub),
        vec!["Archive 1".to_string(), "Archive 2".to_string()]
    );
    assert_eq!(hub.older_chats_label(), None);
}

#[test]
fn weitere_laden_is_absent_on_channels() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(PagedChat {
        account_id: AccountId("teams-org".into()),
        pages: vec![
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:ada@unq.gbl.spaces",
                "Ada Lovelace",
                ConversationKind::Direct,
            )],
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:grace@unq.gbl.spaces",
                "Grace Hopper",
                ConversationKind::Direct,
            )],
        ],
        channels: Vec::new(),
        older_error: None,
        sync_older_pages: false,
        released: std::sync::atomic::AtomicU32::new(1),
        walk: WalkAtOnce::default(),
    }));
    hub.refresh_live_inbox();

    hub.set_section(HubSection::Chats);
    assert_eq!(hub.load_more_conversations_label(), Some("Weitere laden…"));
    hub.set_section(HubSection::Groups);
    assert_eq!(hub.load_more_conversations_label(), Some("Weitere laden…"));
    hub.set_section(HubSection::Channels);
    assert_eq!(hub.load_more_conversations_label(), None);
}

#[test]
fn hub_load_more_keeps_a_meeting_chat_in_the_conversation_list() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(paged_chat(
        "teams-org",
        vec![
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:ada@unq.gbl.spaces",
                "Ada Lovelace",
                ConversationKind::Direct,
            )],
            vec![
                archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:grace@unq.gbl.spaces",
                    "Grace Hopper",
                    ConversationKind::Direct,
                ),
                archive_summary(
                    "teams-org",
                    ContextKind::Work,
                    "19:meet@unq.gbl.spaces",
                    "Sprint notes",
                    ConversationKind::MeetingChat,
                ),
            ],
        ],
    )));
    hub.refresh_live_inbox();
    hub.load_more_conversations();

    assert_eq!(
        visible_titles(&hub),
        vec![
            "Ada Lovelace".to_string(),
            "Grace Hopper".to_string(),
            "Sprint notes".to_string(),
        ]
    );
}

#[test]
fn hub_load_more_keeps_channels_on_their_own_list() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    let mut provider = paged_chat(
        "teams-org",
        vec![
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:ada@unq.gbl.spaces",
                "Ada Lovelace",
                ConversationKind::Direct,
            )],
            vec![archive_summary(
                "teams-org",
                ContextKind::Work,
                "19:grace@unq.gbl.spaces",
                "Grace Hopper",
                ConversationKind::Direct,
            )],
        ],
    );
    provider.channels = vec![ChannelSummary {
        id: "19:general@thread.tacv2".into(),
        account_id: AccountId("teams-org".into()),
        title: "General".into(),
        unread_count: 0,
        latest_line: String::new(),
        team_id: None,
        image: None,
    }];
    hub.attach_chat_provider(Box::new(provider));
    hub.refresh_live_inbox();
    hub.load_more_conversations();

    assert_eq!(
        visible_titles(&hub),
        vec!["Ada Lovelace".to_string(), "Grace Hopper".to_string()]
    );
    assert_eq!(
        hub.visible_channels()
            .iter()
            .map(|channel| channel.title.as_str())
            .collect::<Vec<_>>(),
        vec!["General"]
    );
}
