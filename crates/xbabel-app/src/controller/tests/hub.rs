use super::*;

#[test]
fn title_bar_keeps_context_filter_all_work_and_personal() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    assert_eq!(
        hub.title_bar_context_filters(),
        [
            ContextFilter::All,
            ContextFilter::Work,
            ContextFilter::Personal,
        ]
    );
}

#[test]
fn hub_reports_the_six_icon_rail_sections_in_order() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let sections: Vec<HubSection> = hub
        .area_rail()
        .into_iter()
        .map(|entry| entry.section)
        .collect();
    assert_eq!(
        sections,
        vec![
            HubSection::Today,
            HubSection::Calendar,
            HubSection::Chats,
            HubSection::Groups,
            HubSection::Channels,
            HubSection::Personen,
            HubSection::Calls,
            HubSection::Drafts,
            HubSection::Settings,
        ]
    );
}

#[test]
fn icon_rail_entry_exposes_an_icon_and_a_hover_name() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let rows: Vec<(HubSection, RailIcon, String, bool)> = hub
        .area_rail()
        .into_iter()
        .map(|entry| {
            (
                entry.section,
                entry.icon,
                entry.hover_name,
                entry.paints_text_label,
            )
        })
        .collect();
    assert_eq!(
        rows,
        vec![
            (
                HubSection::Today,
                RailIcon::Today,
                "Heute".to_string(),
                false
            ),
            (
                HubSection::Calendar,
                RailIcon::Calendar,
                "Kalender".to_string(),
                false,
            ),
            (
                HubSection::Chats,
                RailIcon::Chats,
                "Chats".to_string(),
                false
            ),
            (
                HubSection::Groups,
                RailIcon::Groups,
                "Gruppen".to_string(),
                false
            ),
            (
                HubSection::Channels,
                RailIcon::Channels,
                "Kanäle".to_string(),
                false
            ),
            (
                HubSection::Personen,
                RailIcon::Personen,
                "Personen".to_string(),
                false
            ),
            (
                HubSection::Calls,
                RailIcon::Calls,
                "Calls".to_string(),
                false
            ),
            (
                HubSection::Drafts,
                RailIcon::Drafts,
                "Entwürfe".to_string(),
                false,
            ),
            (
                HubSection::Settings,
                RailIcon::Settings,
                "Einstellungen".to_string(),
                false,
            ),
        ]
    );
}

#[test]
fn switching_interface_language_changes_the_rail_hover_name() {
    let store = SqliteHubStore::open_in_memory().expect("open store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    let german: Vec<(HubSection, String)> = hub
        .area_rail()
        .into_iter()
        .map(|entry| (entry.section, entry.hover_name))
        .collect();
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("save language");
    let english: Vec<(HubSection, String)> = hub
        .area_rail()
        .into_iter()
        .map(|entry| (entry.section, entry.hover_name))
        .collect();
    assert_eq!(
        german
            .iter()
            .map(|(section, _)| *section)
            .collect::<Vec<_>>(),
        english
            .iter()
            .map(|(section, _)| *section)
            .collect::<Vec<_>>()
    );
    assert_eq!(
        german,
        vec![
            (HubSection::Today, "Heute".to_string()),
            (HubSection::Calendar, "Kalender".to_string()),
            (HubSection::Chats, "Chats".to_string()),
            (HubSection::Groups, "Gruppen".to_string()),
            (HubSection::Channels, "Kanäle".to_string()),
            (HubSection::Personen, "Personen".to_string()),
            (HubSection::Calls, "Calls".to_string()),
            (HubSection::Drafts, "Entwürfe".to_string()),
            (HubSection::Settings, "Einstellungen".to_string()),
        ]
    );
    assert_eq!(
        english,
        vec![
            (HubSection::Today, "Today".to_string()),
            (HubSection::Calendar, "Calendar".to_string()),
            (HubSection::Chats, "Chats".to_string()),
            (HubSection::Groups, "Groups".to_string()),
            (HubSection::Channels, "Channels".to_string()),
            (HubSection::Personen, "People".to_string()),
            (HubSection::Calls, "Calls".to_string()),
            (HubSection::Drafts, "Drafts".to_string()),
            (HubSection::Settings, "Settings".to_string()),
        ]
    );
}

#[test]
fn direct_participant_email_line_reads_the_summary_in_hand() {
    let chat = ConversationSummary {
        id: "19:ada@unq.gbl.spaces".into(),
        account_id: AccountId("teams-org".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada Lovelace".into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: Some("ada@example.com".into()),
        direct_participant_id: None,
    };

    assert_eq!(
        HubController::direct_participant_email_line(&chat).as_deref(),
        Some("ada@example.com")
    );
}

#[test]
fn hub_rich_actions_edit_react_gif_and_typing_on_open_conversation() {
    use xbabel_core::{ChatLine, ConversationKind, ConversationSummary, MessagePart};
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
        TeamsOrgLibraryChat::connected(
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
        )
        .with_conversation_messages(
            "19:ada_me@unq.gbl.spaces",
            vec![ChatLine::plain("1000", "hi")],
            1000,
        )
        .with_display_name("Arbeit"),
    );
    hub.refresh_live_inbox();
    hub.open_conversation("19:ada_me@unq.gbl.spaces")
        .expect("open");
    hub.settle_open_history();

    hub.edit_open_message("19:ada_me@unq.gbl.spaces", "1000", "hello")
        .expect("edit");
    hub.settle_open_history();
    hub.add_open_reaction("19:ada_me@unq.gbl.spaces", "1000", "👍")
        .expect("react");
    hub.settle_open_history();
    hub.send_open_gif(
        "19:ada_me@unq.gbl.spaces",
        "https://media0.giphy.com/media/a/giphy.gif",
        "Wave",
    )
    .expect("gif");
    hub.settle_open_history();
    hub.soft_delete_open_message("19:ada_me@unq.gbl.spaces", "1000")
        .expect("soft-delete");
    hub.settle_open_history();
    hub.undo_delete_open_message("19:ada_me@unq.gbl.spaces", "1000")
        .expect("undo");
    hub.settle_open_history();
    hub.invoke_open_card_action(
        "19:ada_me@unq.gbl.spaces",
        "1000",
        "messageback",
        r#"{"ok":true}"#,
    )
    .expect("card");
    hub.settle_open_history();

    let lines = hub.open_thread().expect("open").lines.clone();
    assert!(lines.iter().any(|line| line.edited || line.body == "hello"));
    assert!(lines.iter().any(|line| {
        line.parts
            .iter()
            .any(|part| matches!(part, MessagePart::Reaction { .. } | MessagePart::Gif { .. }))
    }));
    let _ = hub.open_read_receipts("19:ada_me@unq.gbl.spaces");
}

#[test]
fn hub_remembers_scheduled_message_from_chatsvc_without_send_clock() {
    use xbabel_core::ScheduledMessage;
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
    let message = ScheduledMessage {
        id: "d/1".into(),
        account_id: AccountId("teams-org".into()),
        conversation_or_channel_id: "19:ada_me@unq.gbl.spaces".into(),
        body: "later".into(),
        send_at_epoch_secs: 1_700_000_000,
    };
    let mut chat = TeamsOrgLibraryChat::connected(AccountId("teams-org".into()), Vec::new());
    chat.remember_scheduled_message(message.clone());
    hub.attach_org_library_chat(chat);
    hub.remember_scheduled_message(message.clone());
    assert_eq!(hub.scheduled_messages(), &[message]);
    hub.cancel_scheduled_message(&AccountId("teams-org".into()), "d/1")
        .expect("cancel goes through ChatProvider after chatsvc remember");
    hub.poll_chat_actions();
    assert!(hub.scheduled_messages().is_empty());
}

#[test]
fn hub_applies_personal_library_listings() {
    use xbabel_core::{ConversationKind, ConversationSummary};
    use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("teams-personal".into()),
            display_name: "Privat".into(),
            provider: ProviderKind::TeamsPersonal,
            context: ContextKind::Personal,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_personal_library_chat(TeamsPersonalLibraryChat::awaiting_listings(AccountId(
        "teams-personal".into(),
    )));
    hub.apply_personal_library_chat(TeamsPersonalLibraryChat::connected(
        AccountId("teams-personal".into()),
        vec![ConversationSummary {
            id: "19:family@thread.v2".into(),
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
        }],
    ));
    hub.refresh_live_inbox();
    assert_eq!(
        hub.visible_conversations()
            .iter()
            .map(|chat| chat.title.as_str())
            .collect::<Vec<_>>(),
        vec!["Family"]
    );
}

#[test]
fn hub_applies_library_listings_to_offline_attach() {
    use xbabel_core::{ConversationKind, ConversationSummary, SessionHealth};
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
    hub.attach_org_library_chat(TeamsOrgLibraryChat::awaiting_listings(AccountId(
        "teams-org".into(),
    )));
    assert_eq!(
        hub.chat_provider_health(&AccountId("teams-org".into())),
        Some(SessionHealth::Offline)
    );

    hub.apply_org_library_chat(TeamsOrgLibraryChat::connected(
        AccountId("teams-org".into()),
        vec![ConversationSummary {
            id: "19:ada_me@unq.gbl.spaces".into(),
            account_id: AccountId("teams-org".into()),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 1,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }],
    ));
    hub.refresh_live_inbox();
    assert_eq!(
        hub.visible_conversations()
            .iter()
            .map(|chat| chat.title.as_str())
            .collect::<Vec<_>>(),
        vec!["Ada Lovelace"]
    );
}

#[test]
fn org_library_open_loads_latest_page_marks_read_and_quiet_hours_keep_badge() {
    use xbabel_core::{ChatLine, ConversationKind, ConversationSummary};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let mut config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("teams-org".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    config.work_quiet_hours.enabled = true;
    config.work_quiet_hours.active_start_hour = 8;
    config.work_quiet_hours.active_end_hour = 18;

    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(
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
        )
        .with_conversation_messages(
            "19:ada_me@unq.gbl.spaces",
            vec![ChatLine {
                root_id: None,
                links: Vec::new(),
                id: "1000".into(),
                body: "Ship the hub".into(),
                parts: Vec::new(),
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
            1000,
        ),
    );
    hub.refresh_live_inbox();

    hub.open_conversation("19:ada_me@unq.gbl.spaces")
        .expect("open Org library Conversation");
    hub.settle_open_history();
    assert_eq!(hub.open_thread().unwrap().lines[0].body, "Ship the hub");
    assert_eq!(hub.visible_conversations()[0].unread_count, 0);
    assert!(hub.chat_error().is_none());

    let alert = hub.note_new_message("19:ada_me@unq.gbl.spaces", 22);
    assert!(alert.badge);
    assert!(!alert.sound);
    assert!(!alert.desktop);
    assert_eq!(hub.visible_conversations()[0].unread_count, 1);
}

#[test]
fn directory_search_error_leaves_conversation_list_and_sets_hub_error() {
    use xbabel_core::{ConversationKind, ConversationSummary};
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
        TeamsOrgLibraryChat::connected(
            AccountId("teams-org".into()),
            vec![ConversationSummary {
                id: "19:existing@unq.gbl.spaces".into(),
                account_id: AccountId("teams-org".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Existing".into(),
                unread_count: 1,
                latest_line: "Ship the hub".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        )
        .with_directory_search_error("substrate people down"),
    );
    hub.refresh_live_inbox();
    assert_eq!(hub.visible_conversations()[0].title, "Existing");

    let err = hub
        .search_directory_people(&AccountId("teams-org".into()), "Ada")
        .unwrap_err();
    assert_eq!(err.message, "substrate people down");
    assert_eq!(hub.chat_error(), Some("substrate people down"));
    assert_eq!(hub.visible_conversations()[0].title, "Existing");
    assert_eq!(hub.visible_conversations()[0].unread_count, 1);
}

#[test]
fn directory_search_error_survives_the_inbox_tick() {
    use xbabel_core::{ConversationKind, ConversationSummary};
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
        TeamsOrgLibraryChat::connected(
            AccountId("teams-org".into()),
            vec![ConversationSummary {
                id: "19:existing@unq.gbl.spaces".into(),
                account_id: AccountId("teams-org".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Existing".into(),
                unread_count: 1,
                latest_line: "Ship the hub".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        )
        .with_directory_search_error("substrate people down"),
    );
    hub.refresh_live_inbox();

    let err = hub
        .search_directory_in_context("joe@example.net")
        .unwrap_err();
    assert_eq!(err.message, "substrate people down");
    assert_eq!(hub.directory_search_error(), Some("substrate people down"));

    hub.apply_background_inbox_refresh(12);

    assert_eq!(hub.directory_search_error(), Some("substrate people down"));
    assert!(hub.chat_error().is_none());
    assert_eq!(hub.visible_conversations()[0].title, "Existing");
}

#[test]
fn background_directory_search_keeps_the_latest_query() {
    use xbabel_core::DirectoryPerson;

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
    let search = HeldDirectorySearch::new(AccountId("teams-org".into()));
    let handle = search.clone();
    hub.attach_chat_provider(Box::new(search));

    hub.note_directory_query("ada");
    assert!(hub.begin_background_directory_search());
    hub.note_directory_query("bea");
    assert!(hub.begin_background_directory_search());
    handle.finish_oldest(vec![DirectoryPerson {
        id: "ada".into(),
        account_id: AccountId("teams-org".into()),
        display_name: "Ada".into(),
        email: Some("ada@contoso.example".into()),
    }]);
    assert!(
        !hub.apply_background_directory_search(),
        "a result for an older query must not fill the dropdown"
    );
    assert!(hub.directory_hits().is_empty());
    handle.finish_oldest(vec![DirectoryPerson {
        id: "bea".into(),
        account_id: AccountId("teams-org".into()),
        display_name: "Bea".into(),
        email: Some("bea@contoso.example".into()),
    }]);
    assert!(hub.apply_background_directory_search());
    assert_eq!(hub.directory_hits().len(), 1);
    assert_eq!(hub.directory_hits()[0].directory_person.id, "bea");
}

#[test]
fn one_to_one_conversation_header_exposes_anrufen_and_video_actions() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{CallStartMedia, ConversationKind, ConversationSummary};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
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
    hub.note_live_session(AccountId("teams-org".into()), 9222);
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(
            AccountId("teams-org".into()),
            vec![ConversationSummary {
                id: "19:ada_me@unq.gbl.spaces".into(),
                account_id: AccountId("teams-org".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        )
        .with_conversation_messages("19:ada_me@unq.gbl.spaces", Vec::new(), 0),
    );
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        AccountId("teams-org".into()),
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    ));
    hub.refresh_live_inbox();
    hub.open_conversation("19:ada_me@unq.gbl.spaces")
        .expect("open 1:1");

    let actions = hub
        .conversation_header_call_actions("19:ada_me@unq.gbl.spaces")
        .expect("1:1 header exposes Anrufen + Video");
    assert!(actions.can_dial);
    assert_eq!(actions.audio_label, "Anrufen");
    assert_eq!(actions.video_label, "Video");

    hub.place_call_with_media("19:ada_me@unq.gbl.spaces", CallStartMedia::Video)
        .expect("dial video from 1:1 header");
    assert!(hub.active_call_camera());
    assert_eq!(hub.section(), HubSection::Calls);
}

#[test]
fn mute_toggle_switches_both_directions_and_reflects_server_forced_mute() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{CallEvent, ConversationKind, ConversationSummary};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let config = two_teams_config();
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let account_id = AccountId("teams:org:1".into());
    hub.note_live_session(account_id.clone(), 9222);
    hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
        account_id.clone(),
        vec![ConversationSummary {
            id: "ada".into(),
            account_id: account_id.clone(),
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
    ));
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        account_id.clone(),
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    ));
    hub.refresh_live_inbox();
    hub.place_call("ada").expect("place");

    assert!(!hub.is_call_muted());
    assert_eq!(hub.call_mute_toggle_label(), "Stumm");

    // First toggle mutes, second toggle unmutes.
    assert!(hub.toggle_mute(&account_id).expect("first toggle"));
    assert!(hub.is_call_muted());
    assert_eq!(hub.call_mute_toggle_label(), "Stumm aufheben");

    assert!(!hub.toggle_mute(&account_id).expect("second toggle"));
    assert!(!hub.is_call_muted());
    assert_eq!(hub.call_mute_toggle_label(), "Stumm");

    // Server-forced mute updates Hub state and reverses the next toggle.
    hub.apply_call_event(account_id.clone(), CallEvent::Muted(true));
    assert!(hub.is_call_muted());
    assert_eq!(hub.call_mute_toggle_label(), "Stumm aufheben");
    assert!(
        !hub.toggle_mute(&account_id)
            .expect("unmute after server mute")
    );
    assert!(!hub.is_call_muted());

    assert_eq!(
        log.borrow().as_slice(),
        &[
            "place:ada".to_string(),
            "refresh_devices".to_string(),
            "list_cameras".to_string(),
            "select_input:default".to_string(),
            "select_output:default".to_string(),
            "select_camera:default".to_string(),
            "set_mic_settings:auto:false".to_string(),
            "mute:true".to_string(),
            "mute:false".to_string(),
            "mute:false".to_string(),
        ]
    );
}

#[test]
fn org_library_send_failure_leaves_cache_and_marks_the_message_not_sent() {
    use xbabel_core::{ChatLine, ConversationKind, ConversationSummary};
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
        TeamsOrgLibraryChat::connected(
            AccountId("teams-org".into()),
            vec![ConversationSummary {
                id: "19:ada_me@unq.gbl.spaces".into(),
                account_id: AccountId("teams-org".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 1,
                latest_line: "Ship the hub".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        )
        .with_conversation_messages(
            "19:ada_me@unq.gbl.spaces",
            vec![ChatLine {
                root_id: None,
                links: Vec::new(),
                id: "1000".into(),
                body: "Ship the hub".into(),
                parts: Vec::new(),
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
            1000,
        ),
    );
    hub.refresh_live_inbox();
    hub.open_conversation("19:ada_me@unq.gbl.spaces")
        .expect("open");
    hub.settle_open_history();

    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(
            AccountId("teams-org".into()),
            vec![ConversationSummary {
                id: "19:ada_me@unq.gbl.spaces".into(),
                account_id: AccountId("teams-org".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 0,
                latest_line: "Ship the hub".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        )
        .with_conversation_messages(
            "19:ada_me@unq.gbl.spaces",
            vec![ChatLine {
                root_id: None,
                links: Vec::new(),
                id: "1000".into(),
                body: "Ship the hub".into(),
                parts: Vec::new(),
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
            1000,
        )
        .with_send_error("chatsvc send down"),
    );

    hub.send_conversation_text("19:ada_me@unq.gbl.spaces", "ping")
        .expect("the send starts through the action pair");
    hub.poll_chat_actions();
    assert_eq!(
        hub.prepared_stream()
            .expect("open stream")
            .messages
            .last()
            .map(|message| (message.body.as_str(), message.pending)),
        Some(("ping", Some(crate::controller::chats::PendingMark::NotSent)))
    );
    assert_eq!(hub.visible_conversations()[0].title, "Ada Lovelace");
    assert_eq!(
        hub.open_thread().unwrap().lines[0].body,
        "Ship the hub",
        "open thread stays after a failed send"
    );

    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(
            AccountId("teams-org".into()),
            vec![ConversationSummary {
                id: "19:ada_me@unq.gbl.spaces".into(),
                account_id: AccountId("teams-org".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 0,
                latest_line: "Ship the hub".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        )
        .with_history_error("chatsvc history down"),
    );
    hub.open_conversation("19:ada_me@unq.gbl.spaces")
        .expect("open returns before the history load");
    hub.settle_open_history();
    assert_eq!(
        hub.open_history_mark(),
        Some(crate::controller::HistoryMark::CouldNotLoad)
    );
    assert_eq!(hub.visible_conversations()[0].title, "Ada Lovelace");
}

#[test]
fn org_library_send_text_appends_to_open_conversation() {
    use xbabel_core::{ChatLine, ConversationKind, ConversationSummary};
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
        TeamsOrgLibraryChat::connected(
            AccountId("teams-org".into()),
            vec![ConversationSummary {
                id: "19:ada_me@unq.gbl.spaces".into(),
                account_id: AccountId("teams-org".into()),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada Lovelace".into(),
                unread_count: 0,
                latest_line: "Ship the hub".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        )
        .with_display_name("Arbeit")
        .with_conversation_messages(
            "19:ada_me@unq.gbl.spaces",
            vec![ChatLine {
                root_id: None,
                links: Vec::new(),
                id: "1000".into(),
                body: "Ship the hub".into(),
                parts: Vec::new(),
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
            1000,
        ),
    );
    hub.refresh_live_inbox();
    hub.open_conversation("19:ada_me@unq.gbl.spaces")
        .expect("open");
    hub.send_conversation_text("19:ada_me@unq.gbl.spaces", "ping")
        .expect("send");
    assert_eq!(
        hub.open_thread().unwrap().lines.last().unwrap().body,
        "ping"
    );
    assert!(hub.chat_error().is_none());
}
