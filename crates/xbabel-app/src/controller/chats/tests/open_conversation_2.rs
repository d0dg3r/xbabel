use super::*;

#[test]
fn hub_audio_popover_defaults_to_auto_deepfilternet_and_switches_low_and_off_music_mode() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{MicSettings, NoiseSuppression};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

    let (mut hub, org) = hub_with_org_call_and_chats();
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        org.clone(),
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    ));
    hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");

    assert_eq!(
        hub.call_mic_settings(),
        MicSettings {
            noise_suppression: NoiseSuppression::Auto,
            music_mode: false,
        }
    );

    let popover_de = hub.call_audio_popover_state();
    assert_eq!(popover_de.refresh_label, "Geräte aktualisieren");
    assert_eq!(popover_de.noise_options.len(), 3);
    assert_eq!(popover_de.noise_options[0].mode, NoiseSuppression::Auto);
    assert_eq!(popover_de.noise_options[0].label, "Auto (DeepFilterNet3)");
    assert!(popover_de.noise_options[0].selected);
    assert_eq!(popover_de.noise_options[1].mode, NoiseSuppression::Low);
    assert!(!popover_de.noise_options[1].selected);
    assert_eq!(popover_de.noise_options[2].mode, NoiseSuppression::Off);
    assert_eq!(popover_de.noise_options[2].label, "Aus (Musikmodus)");
    assert!(!popover_de.noise_options[2].selected);

    hub.set_interface_language(InterfaceLanguage::English)
        .expect("en");
    let popover_en = hub.call_audio_popover_state();
    assert_eq!(popover_en.refresh_label, "Refresh devices");
    assert_eq!(popover_en.noise_options[2].label, "Off (Music mode)");

    hub.set_call_noise_suppression(&org, NoiseSuppression::Low)
        .expect("low");
    assert_eq!(
        hub.call_mic_settings(),
        MicSettings {
            noise_suppression: NoiseSuppression::Low,
            music_mode: false,
        }
    );
    assert!(hub.call_audio_popover_state().noise_options[1].selected);

    hub.set_call_noise_suppression(&org, NoiseSuppression::Off)
        .expect("off music mode");
    assert_eq!(
        hub.call_mic_settings(),
        MicSettings {
            noise_suppression: NoiseSuppression::Off,
            music_mode: true,
        }
    );
    assert!(hub.call_audio_popover_state().noise_options[2].selected);
    assert!(
        log.borrow()
            .iter()
            .any(|entry| entry == "set_mic_settings:low:false")
    );
    assert!(
        log.borrow()
            .iter()
            .any(|entry| entry == "set_mic_settings:off:true")
    );
}

#[test]
fn hub_sync_appends_the_org_providers_older_direct() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let transport = OrgPageScript(std::sync::Arc::new(OrgPageAnswers {
        answers: std::sync::Mutex::new(
            vec![
                (
                    200,
                    serde_json::json!({
                        "conversations": [{
                            "id": "19:ada_me@unq.gbl.spaces",
                            "threadProperties": {
                                "productThreadType": "OneToOneChat",
                                "topic": "Ada Lovelace"
                            },
                            "properties": { "alerts": "0" },
                            "lastMessage": { "content": "hello", "imdisplayname": "Ada Lovelace" }
                        }],
                        "_metadata": { "backwardLink": "https://chatsvc.test/older" }
                    }),
                ),
                (200, serde_json::json!({"value": []})),
                (
                    200,
                    serde_json::json!({
                        "conversations": [{
                            "id": "19:ada_me@unq.gbl.spaces",
                            "threadProperties": {
                                "productThreadType": "OneToOneChat",
                                "topic": "Ada Lovelace"
                            },
                            "properties": { "alerts": "0" },
                            "lastMessage": { "content": "hello", "imdisplayname": "Ada Lovelace" }
                        }],
                        "_metadata": { "backwardLink": "https://chatsvc.test/older" }
                    }),
                ),
                (200, serde_json::json!({"value": []})),
                (
                    200,
                    serde_json::json!({
                        "conversations": [{
                            "id": "19:grace_me@unq.gbl.spaces",
                            "threadProperties": {
                                "productThreadType": "OneToOneChat",
                                "topic": "Grace Hopper"
                            },
                            "properties": { "alerts": "0" },
                            "lastMessage": { "content": "older", "imdisplayname": "Grace Hopper" },
                            "members": [{ "id": "8:orgid:grace-guid" }]
                        }],
                        "_metadata": {}
                    }),
                ),
                (
                    200,
                    serde_json::json!({"value": [{
                        "mri": "8:orgid:grace-guid",
                        "objectId": "grace-guid",
                        "email": "grace@example.com"
                    }]}),
                ),
            ]
            .into(),
        ),
    }));
    let provider = runtime
        .block_on(TeamsOrgLibraryChat::fetch_with_transport(
            transport,
            AccountId("teams-org".into()),
            "emea",
            "account-mri",
        ))
        .expect("Org provider");
    let org = AccountId("teams-org".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: org.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_org_library_chat(provider);
    hub.refresh_live_inbox();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while hub.older_chats_label().is_some() {
        assert!(
            std::time::Instant::now() < deadline,
            "Org archive walk never taken"
        );
        hub.continue_older_conversations();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }

    assert_eq!(hub.older_chats_label(), None);
    assert_eq!(hub.load_more_conversations_label(), None);
    assert_eq!(
        hub.visible_conversations()
            .iter()
            .map(|chat| chat.title.as_str())
            .collect::<Vec<_>>(),
        vec!["Ada Lovelace", "Grace Hopper"]
    );
    let grace = hub
        .visible_conversations()
        .into_iter()
        .find(|chat| chat.id == "19:grace_me@unq.gbl.spaces")
        .expect("grace")
        .clone();
    assert_eq!(
        HubController::direct_participant_email_line(&grace).as_deref(),
        Some("grace@example.com")
    );
}

#[test]
fn one_rejected_shortcut_leaves_the_other_two_default_bindings() {
    use std::sync::{Arc, Mutex};

    use xbabel_core::{HotkeyBinding, HotkeyId, Hotkeys, ProviderError, RecordingHotkeys};

    struct RejectMediaMute {
        log: RecordingHotkeys,
        requested: Arc<Mutex<Vec<HotkeyBinding>>>,
    }

    impl Hotkeys for RejectMediaMute {
        fn bind(&mut self, binding: HotkeyBinding) -> Result<(), ProviderError> {
            self.requested
                .lock()
                .expect("requested")
                .push(binding.clone());
            if binding.chord == "AudioMute" {
                return Err(ProviderError::new("rejected"));
            }
            self.log.bind(binding)
        }

        fn note_fired(&mut self, id: HotkeyId) {
            self.log.note_fired(id);
        }
    }

    let log = RecordingHotkeys::default();
    let requested = Arc::new(Mutex::new(Vec::new()));
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.attach_hotkeys(Box::new(RejectMediaMute {
        log: log.clone(),
        requested: Arc::clone(&requested),
    }));
    hub.install_default_call_hotkeys()
        .expect("rejected mute leaves answer and hangup");

    let requested = requested.lock().expect("requested").clone();
    assert_eq!(
        requested,
        vec![
            HotkeyBinding {
                id: HotkeyId::Mute,
                chord: "AudioMute".into(),
            },
            HotkeyBinding {
                id: HotkeyId::Answer,
                chord: "Super+Shift+A".into(),
            },
            HotkeyBinding {
                id: HotkeyId::Hangup,
                chord: "Super+Shift+H".into(),
            },
        ]
    );
    assert_eq!(
        log.bindings(),
        vec![
            HotkeyBinding {
                id: HotkeyId::Answer,
                chord: "Super+Shift+A".into(),
            },
            HotkeyBinding {
                id: HotkeyId::Hangup,
                chord: "Super+Shift+H".into(),
            },
        ]
    );
}

#[test]
fn hub_places_own_messages_on_the_right_and_other_messages_on_the_left() {
    let org = AccountId("teams-org".into());
    let direct = "19:ada_me@unq.gbl.spaces";
    let group = "19:family@unq.gbl.spaces";
    let channel = "19:channel-general@thread.tacv2";
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: org.clone(),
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
            org.clone(),
            vec![
                ConversationSummary {
                    id: direct.into(),
                    account_id: org.clone(),
                    context: ContextKind::Work,
                    kind: ConversationKind::Direct,
                    title: "Ada".into(),
                    unread_count: 0,
                    latest_line: "theirs".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                },
                ConversationSummary {
                    id: group.into(),
                    account_id: org.clone(),
                    context: ContextKind::Work,
                    kind: ConversationKind::Group,
                    title: "Familie".into(),
                    unread_count: 0,
                    latest_line: "mine".into(),
                    latest_from_self: false,
                    presence: None,
                    direct_participant_email: None,
                    direct_participant_id: None,
                },
            ],
            vec![ChannelSummary {
                id: channel.into(),
                account_id: org,
                title: "General".into(),
                unread_count: 0,
                latest_line: "theirs".into(),
                team_id: None,
                image: None,
            }],
        )
        .with_conversation_messages(
            direct,
            vec![
                ChatLine::plain("1", "theirs").with_from_self(false),
                ChatLine::plain("2", "mine").with_from_self(true),
            ],
            2,
        )
        .with_conversation_messages(
            group,
            vec![
                ChatLine::plain("3", "mine").with_from_self(true),
                ChatLine::plain("4", "theirs").with_from_self(false),
            ],
            4,
        )
        .with_conversation_messages(
            channel,
            vec![
                ChatLine::plain("5", "theirs").with_from_self(false),
                ChatLine::plain("6", "mine").with_from_self(true),
            ],
            6,
        ),
    );
    hub.refresh_live_inbox();

    hub.open_conversation(direct).expect("direct Conversation");
    hub.settle_open_history();
    assert_eq!(
        hub.open_message_placements(),
        vec![MessagePlacement::Left, MessagePlacement::Right]
    );
    hub.open_conversation(group).expect("group Conversation");
    hub.settle_open_history();
    assert_eq!(
        hub.open_message_placements(),
        vec![MessagePlacement::Right, MessagePlacement::Left]
    );
    hub.open_channel(channel).expect("Channel");
    hub.settle_open_history();
    assert_eq!(
        hub.open_message_placements(),
        vec![MessagePlacement::Left, MessagePlacement::Right]
    );
}

#[test]
fn hub_exposes_code_block_source_language_and_copy_on_an_open_conversation() {
    use xbabel_core::MessagePart;

    let org = AccountId("teams-org".into());
    let direct = "19:ada_me@unq.gbl.spaces";
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: org.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(
            org.clone(),
            vec![ConversationSummary {
                id: direct.into(),
                account_id: org,
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "See this".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        )
        .with_conversation_messages(
            direct,
            vec![ChatLine {
                root_id: None,
                links: Vec::new(),
                id: "1".into(),
                body: "See this".into(),
                parts: vec![MessagePart::CodeBlock {
                    source: "let x = 1;".into(),
                    language: Some("rust".into()),
                }],
                edited: false,
                edit_locked: false,
                own_text: None,
                delete_locked: false,
                deleted: false,
                from_self: false,
                sender_id: None,
                sender_name: None,
                sent_epoch_secs: None,
            }],
            1,
        ),
    );
    hub.refresh_live_inbox();
    hub.open_conversation(direct).expect("Conversation");
    hub.settle_open_history();

    let blocks = hub.open_code_blocks();
    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0].source, "let x = 1;");
    assert_eq!(blocks[0].language.as_deref(), Some("rust"));
    assert_eq!(blocks[0].copy_source, "let x = 1;");
}

#[test]
fn copying_an_open_code_block_uses_its_copy_source() {
    use xbabel_core::MessagePart;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.open_thread = Some(OpenThread {
        conversation_id: "19:ada".into(),
        lines: vec![ChatLine {
            root_id: None,
            links: Vec::new(),
            id: "1".into(),
            body: String::new(),
            parts: vec![MessagePart::CodeBlock {
                source: "let x = 1;".into(),
                language: Some("rust".into()),
            }],
            edited: false,
            edit_locked: false,
            own_text: None,
            delete_locked: false,
            deleted: false,
            from_self: false,
            sender_id: None,
            sender_name: None,
            sent_epoch_secs: None,
        }],
    });

    let blocks = hub.open_code_blocks();
    assert_eq!(hub.code_block_clipboard_text(&blocks[0]), "let x = 1;");
}

#[test]
fn active_icon_restores_its_last_opened_row_and_hides_it_on_the_other_icons() {
    let org = AccountId("teams-org".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: org.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let conversation = |id: &str, kind: ConversationKind, title: &str| ConversationSummary {
        id: id.into(),
        account_id: org.clone(),
        context: ContextKind::Work,
        kind,
        title: title.into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    };
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected_with_channels(
            org.clone(),
            vec![
                conversation("ada", ConversationKind::Direct, "Ada"),
                conversation("fam", ConversationKind::Group, "Family"),
            ],
            vec![ChannelSummary {
                id: "ops".into(),
                account_id: org,
                title: "Ops".into(),
                unread_count: 0,
                latest_line: String::new(),
                team_id: None,
                image: None,
            }],
        )
        .with_conversation_messages("ada", vec![ChatLine::plain("m-ada", "from ada")], 1)
        .with_conversation_messages("fam", vec![ChatLine::plain("m-fam", "from family")], 2)
        .with_conversation_messages("ops", vec![ChatLine::plain("m-ops", "from ops")], 3),
    );
    hub.refresh_live_inbox();

    let stream = |hub: &HubController| {
        hub.open_thread()
            .and_then(|open| open.lines.first())
            .map(|line| line.body.clone())
    };

    hub.set_section(HubSection::Chats);
    hub.open_conversation("ada").expect("open Direct");
    hub.settle_open_history();
    assert_eq!(stream(&hub).as_deref(), Some("from ada"));

    hub.set_section(HubSection::Groups);
    assert_eq!(stream(&hub), None);

    hub.open_conversation("fam").expect("open Group");
    hub.settle_open_history();
    assert_eq!(stream(&hub).as_deref(), Some("from family"));

    hub.set_section(HubSection::Channels);
    assert_eq!(stream(&hub), None);

    hub.open_channel("ops").expect("open Channel");
    hub.settle_open_history();
    assert_eq!(stream(&hub).as_deref(), Some("from ops"));

    hub.set_section(HubSection::Chats);
    assert_eq!(stream(&hub).as_deref(), Some("from ada"));

    hub.set_section(HubSection::Groups);
    assert_eq!(stream(&hub).as_deref(), Some("from family"));

    hub.set_section(HubSection::Channels);
    assert_eq!(stream(&hub).as_deref(), Some("from ops"));
}

#[test]
fn the_hub_keeps_each_icons_open_on_the_stream() {
    let org = AccountId("teams-org".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: org.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let conversation = |id: &str, kind: ConversationKind, title: &str| ConversationSummary {
        id: id.into(),
        account_id: org.clone(),
        context: ContextKind::Work,
        kind,
        title: title.into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    };
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(
            org.clone(),
            vec![
                conversation("ada", ConversationKind::Direct, "Ada"),
                conversation("fam", ConversationKind::Group, "Family"),
            ],
        )
        .with_conversation_messages("ada", vec![ChatLine::plain("m-ada", "from ada")], 1)
        .with_conversation_messages(
            "fam",
            vec![ChatLine::plain("m-fam", "from family")],
            2,
        ),
    );
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Chats);
    hub.open_conversation("ada").expect("open Direct");
    hub.set_section(HubSection::Groups);
    hub.open_conversation("fam").expect("open Group");

    hub.set_section(HubSection::Chats);
    assert_eq!(hub.conversation_stream().open_id(), Some("ada"));
    hub.set_section(HubSection::Groups);
    assert_eq!(hub.conversation_stream().open_id(), Some("fam"));
}

#[test]
fn the_hub_prepares_the_open_stream_with_the_title_and_the_code_block() {
    let work = AccountId("teams-org".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: work.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let mut line = ChatLine::plain("m-ada", "see");
    line.parts.push(xbabel_core::MessagePart::CodeBlock {
        source: "fn main() {}".into(),
        language: Some("rust".into()),
    });
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(
            work.clone(),
            vec![ConversationSummary {
                id: "ada".into(),
                account_id: work,
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 1,
                latest_line: "see".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        )
        .with_conversation_messages("ada", vec![line], 1),
    );
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Chats);
    hub.open_conversation("ada").expect("open");
    hub.settle_open_history();

    let prepared = hub.prepared_stream().expect("prepared stream");
    assert_eq!(prepared.title, "Ada");
    assert_eq!(prepared.messages.len(), 1);
    assert_eq!(prepared.messages[0].body, "see");
    match &prepared.messages[0].parts[..] {
        [xbabel_core::MessagePart::CodeBlock { source, language }] => {
            assert_eq!(source, "fn main() {}");
            assert_eq!(language.as_deref(), Some("rust"));
        }
        other => panic!("code block was not on the message: {other:?}"),
    }
}

#[test]
fn context_change_hides_a_remembered_row_until_the_context_includes_it() {
    let work = AccountId("teams-org".into());
    let personal = AccountId("teams-home".into());
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: work.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: personal.clone(),
                display_name: "Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            },
        ],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(
            work.clone(),
            vec![ConversationSummary {
                id: "ada".into(),
                account_id: work,
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 1,
                latest_line: "from ada".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        )
        .with_conversation_messages("ada", vec![ChatLine::plain("m-ada", "from ada")], 1),
    );
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Chats);
    hub.open_conversation("ada").expect("open Direct");
    hub.settle_open_history();
    assert_eq!(
        hub.open_thread()
            .and_then(|open| open.lines.first())
            .map(|line| line.body.as_str()),
        Some("from ada")
    );

    hub.set_context_filter(ContextFilter::Personal);
    assert!(
        hub.chat_list_rows()
            .iter()
            .all(|row| row.conversation_id != "ada")
    );
    assert!(hub.open_thread().is_none());

    hub.set_context_filter(ContextFilter::Work);
    assert_eq!(
        hub.open_thread()
            .and_then(|open| open.lines.first())
            .map(|line| line.body.as_str()),
        Some("from ada")
    );
    assert!(
        hub.chat_list_rows()
            .iter()
            .any(|row| row.conversation_id == "ada")
    );
}

#[test]
fn switching_interface_language_changes_the_code_label_and_keeps_badge_email_and_time() {
    let org = AccountId("teams:org:1".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: org.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let at = chrono::Local
        .with_ymd_and_hms(2026, 3, 14, 14, 5, 0)
        .single()
        .expect("14:05 local");
    hub.attach_chat_provider(Box::new(ListedConversations {
        account_id: org.clone(),
        conversations: vec![ConversationSummary {
            id: "ada".into(),
            account_id: org,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 0,
            latest_line: "```\nprint(1)\n```\n".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some("ada@example.com".into()),
            direct_participant_id: None,
        }],
        image: None,
        latest_at: Some(at.timestamp()),
    }));
    hub.refresh_live_inbox();

    let german = hub.chat_list_rows().into_iter().next().expect("row");
    assert_eq!(german.preview, "Codeblock");

    hub.set_interface_language(InterfaceLanguage::English)
        .expect("english");
    let english = hub.chat_list_rows().into_iter().next().expect("row");
    assert_eq!(english.preview, "Code block");
    assert_eq!(english.account_badge, "Arbeit");
    assert_eq!(
        english.direct_participant_email.as_deref(),
        Some("ada@example.com")
    );
    assert_eq!(english.time, "14:05");
}

#[test]
fn chat_jk_stepping_is_noop_when_empty_or_text_input_focused() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_section(HubSection::Chats);

    // Empty list is a no-op.
    assert!(!hub.step_chat_selection_by_key("j", false));
    assert_eq!(hub.selected_conversation_id(), None);

    // With a conversation, focused text input or non-Chats section is ignored.
    hub.cached_conversations.push(ConversationSummary {
        id: "c1".into(),
        account_id: AccountId("teams:org:1".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Anna".into(),
        unread_count: 0,
        latest_line: "Hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    assert!(!hub.step_chat_selection_by_key("j", true));
    assert_eq!(hub.selected_conversation_id(), None);

    hub.set_section(HubSection::Today);
    assert!(!hub.step_chat_selection_by_key("j", false));
    assert_eq!(hub.selected_conversation_id(), None);
}

#[test]
fn pro_stream_groups_consecutive_same_author_messages() {
    let acct = AccountId("teams:org:1".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: acct.clone(),
            display_name: "Joe Meier".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.cached_conversations.push(ConversationSummary {
        id: "19:mara".into(),
        account_id: acct,
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Mara Vance".into(),
        unread_count: 0,
        latest_line: "ok".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.open_thread = Some(OpenThread {
        conversation_id: "19:mara".into(),
        lines: vec![
            ChatLine::plain("1", "Erste Nachricht"),
            ChatLine::plain("2", "Zweite Nachricht von Mara"),
            ChatLine::plain("3", "Meine Antwort").with_from_self(true),
            ChatLine::plain("4", "Noch ein Nachtrag").with_from_self(true),
        ],
    });

    let stream = hub.open_pro_stream_messages();
    assert_eq!(stream.len(), 4);
    assert!(!stream[0].from_self);
    assert!(!stream[0].grouped);
    assert_eq!(stream[0].author_label, "Mara Vance");
    assert_eq!(stream[0].initials, "MV");

    assert!(!stream[1].from_self);
    assert!(stream[1].grouped);

    assert!(stream[2].from_self);
    assert!(!stream[2].grouped);
    assert_eq!(stream[2].author_label, "Du");
    assert_eq!(stream[2].initials, "JM");

    assert!(stream[3].from_self);
    assert!(stream[3].grouped);
}

#[test]
fn open_conversation_inline_draft_surfaces_and_applies_without_sending() {
    use xbabel_core::{DraftProposal, DraftProposalKind};
    use xbabel_store::DraftStore;

    let acct = AccountId("teams:org:1".into());
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .create_draft(&DraftProposal {
            id: "draft-inline-1".into(),
            kind: DraftProposalKind::ChatReply,
            context_id: ContextKind::Work,
            account_id: acct,
            conversation_id: Some("19:mara".into()),
            body: "Klingt gut, ich schaue mir den PR um 14:00 an.".into(),
            event_id: None,
            title: None,
            start_epoch_secs: None,
            end_epoch_secs: None,
            description: None,
            location: None,
        })
        .expect("create draft");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.selected_conversation_account = Some(AccountId("teams:org:1".into()));
    hub.open_thread = Some(OpenThread {
        conversation_id: "19:mara".into(),
        lines: Vec::new(),
    });

    let inline = hub
        .open_conversation_inline_draft()
        .expect("inline draft for open conversation");
    assert_eq!(inline.draft_id, "draft-inline-1");
    assert_eq!(
        inline.body,
        "Klingt gut, ich schaue mir den PR um 14:00 an."
    );

    let applied = hub
        .apply_inline_conversation_draft(&inline.draft_id)
        .expect("apply draft");
    assert_eq!(applied, "Klingt gut, ich schaue mir den PR um 14:00 an.");
    assert_eq!(hub.open_conversation_inline_draft(), None);
    // Never auto-sends: thread lines remain empty.
    assert!(hub.open_thread().expect("open").lines.is_empty());
    // Prefill is staged for the composer.
    let prefill = hub.take_composer_prefill().expect("prefill");
    assert_eq!(prefill.body, applied);
}

#[test]
fn dismissing_inline_conversation_draft_removes_it_without_prefill() {
    use xbabel_core::{DraftProposal, DraftProposalKind};
    use xbabel_store::DraftStore;

    let acct = AccountId("teams:org:1".into());
    let mut store = SqliteHubStore::open_in_memory().expect("store");
    store
        .create_draft(&DraftProposal {
            id: "draft-inline-dismiss".into(),
            kind: DraftProposalKind::ChatReply,
            context_id: ContextKind::Work,
            account_id: acct,
            conversation_id: Some("19:mara".into()),
            body: "Bitte verwerfen".into(),
            event_id: None,
            title: None,
            start_epoch_secs: None,
            end_epoch_secs: None,
            description: None,
            location: None,
        })
        .expect("create draft");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.selected_conversation_account = Some(AccountId("teams:org:1".into()));
    hub.open_thread = Some(OpenThread {
        conversation_id: "19:mara".into(),
        lines: Vec::new(),
    });

    assert!(hub.open_conversation_inline_draft().is_some());
    hub.dismiss_inline_conversation_draft("draft-inline-dismiss")
        .expect("dismiss");
    assert_eq!(hub.open_conversation_inline_draft(), None);
    assert!(hub.take_composer_prefill().is_none());
}

#[test]
fn context_inspector_toggles_via_action_and_ctrl_dot_shortcut() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_section(HubSection::Chats);

    assert!(hub.context_inspector_open());
    assert!(!hub.toggle_context_inspector());
    assert!(!hub.context_inspector_open());

    assert!(hub.handle_context_inspector_shortcut(true, "."));
    assert!(hub.context_inspector_open());

    assert!(!hub.handle_context_inspector_shortcut(false, "."));
    assert!(!hub.handle_context_inspector_shortcut(true, "k"));
    assert!(hub.context_inspector_open());

    hub.set_section(HubSection::Calendar);
    assert!(!hub.handle_context_inspector_shortcut(true, "."));
    assert!(hub.context_inspector_open());
}

#[test]
fn ctrl_dot_follows_an_open_group() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.set_section(HubSection::Groups);
    hub.open_thread = Some(OpenThread {
        conversation_id: "fam".into(),
        lines: Vec::new(),
    });

    assert!(hub.context_inspector_open());
    assert!(hub.handle_context_inspector_shortcut(true, "."));
    assert!(!hub.context_inspector_open());
}
