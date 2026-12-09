use super::*;
use crate::controller::tests::{WalkAtOnce, walks_at_once};

#[test]
fn the_open_channel_send_stays_on_that_channel() {
    let channel_account = AccountId("teams-org".into());
    let conversation_account = AccountId("teams-personal".into());
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: channel_account.clone(),
                display_name: "Arbeit".into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            },
            AccountConfig {
                id: conversation_account.clone(),
                display_name: "Privat".into(),
                provider: ProviderKind::TeamsPersonal,
                context: ContextKind::Personal,
            },
        ],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let channel_sent = Rc::new(RefCell::new(Vec::new()));
    let conversation_sent = Rc::new(RefCell::new(Vec::new()));
    hub.attach_chat_provider(Box::new(RecordingChat {
        account_id: conversation_account.clone(),
        conversations: vec![ConversationSummary {
            id: "ops".into(),
            account_id: conversation_account.clone(),
            context: ContextKind::Personal,
            kind: ConversationKind::Direct,
            title: "Ops chat".into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }],
        channels: Vec::new(),
        sent: Rc::clone(&conversation_sent),
    }));
    hub.attach_chat_provider(Box::new(RecordingChat {
        account_id: channel_account.clone(),
        conversations: Vec::new(),
        channels: vec![ChannelSummary {
            id: "ops".into(),
            account_id: channel_account.clone(),
            title: "Ops".into(),
            unread_count: 0,
            latest_line: String::new(),
            team_id: None,
            image: None,
        }],
        sent: Rc::clone(&channel_sent),
    }));
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Channels);
    hub.open_channel("ops").expect("open channel");

    hub.send_open_text("ops", "hello").expect("send");

    assert_eq!(
        channel_sent.borrow().as_slice(),
        [("ops".to_string(), "hello".to_string())]
    );
    assert!(conversation_sent.borrow().is_empty());
}

#[test]
fn an_org_walk_does_not_count_a_page_on_the_hub() {
    struct WalkingChat {
        account_id: AccountId,
        walked: std::sync::atomic::AtomicBool,
        walk: WalkAtOnce,
    }

    impl ChatProvider for WalkingChat {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn session_health(&self) -> xbabel_core::SessionHealth {
            xbabel_core::SessionHealth::Connected
        }

        fn list_conversations(
            &self,
        ) -> Result<Vec<ConversationSummary>, xbabel_core::ProviderError> {
            Ok(vec![ConversationSummary {
                id: "newest".into(),
                account_id: self.account_id.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Newest".into(),
                unread_count: 0,
                latest_line: String::new(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }])
        }

        fn has_conversation_list(&self) -> bool {
            true
        }

        fn syncs_older_conversation_pages(&self) -> bool {
            true
        }

        fn has_older_conversations(&self) -> bool {
            !self.walked.load(std::sync::atomic::Ordering::Acquire)
        }

        fn load_more_conversations(
            &self,
        ) -> Result<Vec<ConversationSummary>, xbabel_core::ProviderError> {
            self.walked
                .store(true, std::sync::atomic::Ordering::Release);
            Ok(vec![ConversationSummary {
                id: "older".into(),
                account_id: self.account_id.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Older".into(),
                unread_count: 0,
                latest_line: String::new(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }])
        }

        fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, xbabel_core::ProviderError> {
            Ok(Vec::new())
        }

        fn send_text(&mut self, _: &str, _: &str) -> Result<(), xbabel_core::ProviderError> {
            Ok(())
        }

        fn mark_read(&mut self, _: &str) -> Result<(), xbabel_core::ProviderError> {
            Ok(())
        }

        walks_at_once!();
    }

    let account_id = AccountId("teams-org".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: account_id.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(WalkingChat {
        account_id: account_id.clone(),
        walked: std::sync::atomic::AtomicBool::new(false),
        walk: WalkAtOnce::default(),
    }));
    hub.refresh_live_inbox();
    assert_eq!(hub.listed_conversation_pages(&account_id), 1);

    hub.ask_conversation_list();

    let titles: Vec<_> = hub
        .visible_conversations()
        .iter()
        .map(|chat| chat.title.clone())
        .collect();
    assert_eq!(titles, vec!["Newest".to_string(), "Older".to_string()]);
    assert_eq!(hub.listed_conversation_pages(&account_id), 1);
}

#[test]
fn list_preview_prefixes_my_last_line() {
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
    hub.set_context_filter(ContextFilter::Work);
    hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
        org.clone(),
        vec![ConversationSummary {
            id: "19:ada_me@unq.gbl.spaces".into(),
            account_id: org,
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: true,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }],
    ));
    hub.refresh_live_inbox();
    let row = hub
        .chat_list_rows()
        .into_iter()
        .find(|row| row.title == "Ada")
        .expect("ada");
    assert_eq!(row.preview, "Du: hi");
}

#[test]
fn hidden_conversation_leaves_the_list_and_pinned_sorts_first() {
    let org = AccountId("teams-org".into());
    let row = |id: &str, title: &str| ConversationSummary {
        id: id.into(),
        account_id: org.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: title.into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    };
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
    hub.set_context_filter(ContextFilter::Work);
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(
            org.clone(),
            vec![
                row("19:zed_me@unq.gbl.spaces", "Zed"),
                row("19:ada_me@unq.gbl.spaces", "Ada"),
                row("19:hide_me@unq.gbl.spaces", "Hidden"),
            ],
        )
        .with_list_flags(vec![
            ("19:zed_me@unq.gbl.spaces".into(), true, false, false),
            ("19:hide_me@unq.gbl.spaces".into(), false, false, true),
        ]),
    );
    hub.refresh_live_inbox();
    let titles: Vec<_> = hub
        .visible_conversations()
        .into_iter()
        .map(|chat| chat.title.as_str())
        .collect();
    assert_eq!(titles, ["Zed", "Ada"]);
}

#[test]
fn org_direct_from_the_list_dials_the_participant_not_an_empty_roster() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{CallStartMedia, CallState, ConversationKind, ConversationSummary};

    let (mut hub, org, _personal) = hub_with_org_and_personal_directory();
    let conversation_id = "19:me_ada@unq.gbl.spaces";
    let participant_id = "8:orgid:ada-guid";
    hub.cached_conversations = vec![ConversationSummary {
        id: conversation_id.into(),
        account_id: org.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada Lovelace".into(),
        unread_count: 0,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: Some("ada@contoso.example".into()),
        direct_participant_id: Some(participant_id.into()),
    }];
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_call_provider(Box::new(RecordingDial {
        account_id: org,
        log: Rc::clone(&log),
        state: None,
    }));

    hub.place_call_with_media(conversation_id, CallStartMedia::Audio)
        .expect("Anrufen from the open 1:1");
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Dialing)
    );
    assert_eq!(log.borrow().as_slice(), [participant_id.to_string()]);
}

#[test]
fn personal_page_progress_shows_the_hub_banner() {
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_teams::personal_call::{
        LivePersonalCallTransport, PersonalPageExchange, TeamsPersonalLibraryCall,
    };

    struct ProgressPage {
        given: Cell<bool>,
    }
    impl PersonalPageExchange for ProgressPage {
        fn exchange(
            &mut self,
            _method: &str,
            _url: &str,
            _body: &serde_json::Value,
        ) -> Result<serde_json::Value, ProviderError> {
            Ok(serde_json::json!({}))
        }

        fn last_progress(&mut self) -> Result<Option<serde_json::Value>, ProviderError> {
            if self.given.get() {
                return Ok(None);
            }
            self.given.set(true);
            Ok(Some(serde_json::json!({
                "participants": {
                    "from": { "id": "8:live:ada", "displayName": "Ada" }
                },
                "turnPassword": "TURN-PASSWORD-FAKE"
            })))
        }
    }

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
        personal,
        LivePersonalCallTransport::on_page(Rc::new(RefCell::new(Box::new(ProgressPage {
            given: Cell::new(false),
        })))),
    ));

    hub.poll_calls(9);
    let banner = hub
        .incoming_call_banner()
        .expect("a page progress frame uses the Hub banner");
    assert_eq!(banner.caller_name, "Ada");
    assert!(
        !banner.title.contains("TURN-PASSWORD-FAKE"),
        "the banner must not show the TURN password, got {}",
        banner.title
    );
    assert!(hub.active_stage().is_none());
}

#[test]
fn rejecting_personal_page_progress_stops_the_ring() {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;
    use xbabel_core::CallState;
    use xbabel_teams::personal_call::{
        LivePersonalCallTransport, PersonalPageExchange, TeamsPersonalLibraryCall,
    };

    struct ProgressPage {
        calls: Rc<RefCell<Vec<String>>>,
        given: Cell<bool>,
    }
    impl PersonalPageExchange for ProgressPage {
        fn exchange(
            &mut self,
            method: &str,
            url: &str,
            body: &serde_json::Value,
        ) -> Result<serde_json::Value, ProviderError> {
            self.calls
                .borrow_mut()
                .push(format!("{method} {url} {body}"));
            Ok(serde_json::json!({}))
        }

        fn last_progress(&mut self) -> Result<Option<serde_json::Value>, ProviderError> {
            if self.given.get() {
                return Ok(None);
            }
            self.given.set(true);
            Ok(Some(serde_json::json!({
                "participants": {
                    "from": { "id": "8:live:ada", "displayName": "Ada" }
                },
                "groupChat": { "threadId": "19:me-personal_ada@unq.gbl.spaces" }
            })))
        }
    }

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    let calls = Rc::new(RefCell::new(Vec::new()));
    hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
        personal.clone(),
        LivePersonalCallTransport::on_page(Rc::new(RefCell::new(Box::new(ProgressPage {
            calls: Rc::clone(&calls),
            given: Cell::new(false),
        })))),
    ));
    hub.poll_calls(9);

    hub.reject_call(&personal)
        .expect("Ablehnen stops the Personal ring");

    assert!(hub.incoming_call_banner().is_none());
    assert_ne!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Connected)
    );
    let posted = calls.borrow().join("\n");
    assert!(
        posted.contains("https://api.flightproxy.skype.com/api/v2/cp/conv.skype.com/conv/19%3Ame-personal_ada%40unq.gbl.spaces/leave"),
        "Ablehnen posts Personal leave, got {posted}"
    );
    assert!(
        !posted.contains("epconv"),
        "Ablehnen must not use the Org route, got {posted}"
    );
    assert!(hub.active_stage().is_none());
}

#[test]
fn personal_anrufen_drops_wave2_notice_when_page_commands_succeed() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{CallStartMedia, CallState};
    use xbabel_teams::personal_call::{
        LivePersonalCallTransport, PersonalPageExchange, TeamsPersonalLibraryCall,
    };

    struct OkPage;
    impl PersonalPageExchange for OkPage {
        fn exchange(
            &mut self,
            _method: &str,
            url: &str,
            _body: &serde_json::Value,
        ) -> Result<serde_json::Value, xbabel_core::ProviderError> {
            if url == "https://edge.skype.com/trap/tokens" {
                return Ok(serde_json::json!({
                    "tokens": [{ "realm": "edge.skype.com", "username": "turn-user" }]
                }));
            }
            Ok(serde_json::json!({}))
        }
    }

    let (mut hub, _org, personal) = hub_with_org_and_personal_directory();
    hub.set_context_filter(ContextFilter::Personal);
    let page: Rc<RefCell<Box<dyn PersonalPageExchange>>> = Rc::new(RefCell::new(Box::new(OkPage)));
    hub.attach_personal_library_call(TeamsPersonalLibraryCall::with_transport(
        personal,
        LivePersonalCallTransport::on_page(page),
    ));
    let rows = hub
        .search_directory_in_context("Mia")
        .expect("Personal directory search");
    let actions = rows[0].call_actions.expect("Anrufen");
    assert!(actions.can_dial);
    assert!(!actions.wave2_unavailable);
    hub.call_directory_person(&rows[0].directory_person, CallStartMedia::Audio)
        .expect("Anrufen places the Personal Call");
    assert_eq!(
        hub.call_banner().map(|banner| banner.state),
        Some(CallState::Dialing)
    );
    assert!(hub.active_stage().is_none());
    assert!(hub.chat_error().is_none());
}

#[test]
fn chat_list_marks_only_the_opened_account_row_when_ids_repeat() {
    use xbabel_core::{ConversationKind, ConversationSummary};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;
    use xbabel_teams::personal_chat::TeamsPersonalLibraryChat;

    let (mut hub, org, personal) = hub_with_org_and_personal_directory();
    let notes = |account_id: &AccountId, context| ConversationSummary {
        id: "48:notes".into(),
        account_id: account_id.clone(),
        context,
        kind: ConversationKind::Direct,
        title: "Notizen".into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    };
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(org.clone(), vec![notes(&org, ContextKind::Work)])
            .with_conversation_messages("48:notes", Vec::new(), 1),
    );
    hub.attach_personal_library_chat(
        TeamsPersonalLibraryChat::connected(
            personal.clone(),
            vec![notes(&personal, ContextKind::Personal)],
        )
        .with_messages("48:notes", Vec::new()),
    );
    hub.refresh_live_inbox();
    hub.open_account_conversation(&personal, "48:notes")
        .expect("open personal notes");

    let selected: Vec<String> = hub
        .chat_list_rows()
        .into_iter()
        .filter(|row| row.selected)
        .map(|row| row.account_badge)
        .collect();
    assert_eq!(selected, vec!["Privat".to_string()]);
}

#[test]
fn hub_exposes_a_code_block_without_a_language_on_an_open_channel() {
    use xbabel_core::MessagePart;

    let org = AccountId("teams-org".into());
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
            Vec::new(),
            vec![ChannelSummary {
                id: channel.into(),
                account_id: org,
                title: "General".into(),
                unread_count: 0,
                latest_line: "notes".into(),
                team_id: None,
                image: None,
            }],
        )
        .with_conversation_messages(
            channel,
            vec![ChatLine {
                id: "9".into(),
                body: "notes".into(),
                parts: vec![MessagePart::CodeBlock {
                    source: "print(1)".into(),
                    language: None,
                }],
                edited: false,
                deleted: false,
                from_self: true,
                sender_id: None,
                sender_name: None,
            }],
            9,
        ),
    );
    hub.refresh_live_inbox();
    hub.open_channel(channel).expect("Channel");

    let blocks = hub.open_code_blocks();
    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0].source, "print(1)");
    assert_eq!(blocks[0].language, None);
    assert_eq!(blocks[0].copy_source, "print(1)");
}

#[test]
fn chat_list_row_keeps_the_account_badge_and_direct_participant_email() {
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
    let ada = ConversationSummary {
        id: "ada".into(),
        account_id: org.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada Lovelace".into(),
        unread_count: 1,
        latest_line: "Ship the hub".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: Some("ada@example.com".into()),
        direct_participant_id: None,
    };
    hub.attach_chat_provider(Box::new(ListedConversations {
        account_id: org,
        conversations: vec![ada],
        image: None,
        latest_at: None,
    }));
    hub.refresh_live_inbox();

    let row = hub.chat_list_rows().into_iter().next().expect("row");
    assert_eq!(row.account_badge, "Arbeit");
    assert_eq!(
        row.direct_participant_email.as_deref(),
        Some("ada@example.com")
    );
    assert_eq!(row.preview, "Ship the hub");
}

#[test]
fn chat_list_puts_the_most_recent_conversation_first() {
    let org = AccountId("teams:org:1".into());
    let personal = AccountId("teams:personal:1".into());
    let config = HubConfig {
        accounts: vec![
            AccountConfig {
                id: org.clone(),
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
    let summary = |id: &str, account_id: &AccountId, context, title: &str| ConversationSummary {
        id: id.into(),
        account_id: account_id.clone(),
        context,
        kind: ConversationKind::Direct,
        title: title.into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    };
    hub.attach_chat_provider(Box::new(ListedConversations {
        account_id: org.clone(),
        conversations: vec![summary("ada", &org, ContextKind::Work, "Ada Lovelace")],
        image: None,
        latest_at: Some(100),
    }));
    hub.attach_chat_provider(Box::new(ListedConversations {
        account_id: personal.clone(),
        conversations: vec![summary("zed", &personal, ContextKind::Personal, "Zed Shaw")],
        image: None,
        latest_at: Some(200),
    }));
    hub.refresh_live_inbox();

    let titles: Vec<&str> = hub
        .visible_conversations()
        .iter()
        .map(|chat| chat.title.as_str())
        .collect();
    assert_eq!(titles, vec!["Zed Shaw", "Ada Lovelace"]);
}

#[test]
fn chats_list_keeps_direct_and_bot_only() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let account = AccountId("work".into());
    let row = |id: &str, kind: ConversationKind, title: &str| ConversationSummary {
        id: id.into(),
        account_id: account.clone(),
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
    hub.cached_conversations
        .push(row("ada", ConversationKind::Direct, "Ada"));
    hub.cached_conversations
        .push(row("bot", ConversationKind::Bot, "Deploy bot"));
    hub.cached_conversations
        .push(row("fam", ConversationKind::Group, "Family"));
    hub.cached_conversations
        .push(row("meet", ConversationKind::MeetingChat, "Sprint"));

    let titles: Vec<String> = hub
        .chat_list_rows()
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(titles, vec!["Ada".to_string(), "Deploy bot".to_string()]);
}

#[test]
fn groups_list_keeps_group_and_meeting_chat_only() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");
    let account = AccountId("work".into());
    let row = |id: &str, kind: ConversationKind, title: &str| ConversationSummary {
        id: id.into(),
        account_id: account.clone(),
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
    hub.cached_conversations
        .push(row("ada", ConversationKind::Direct, "Ada"));
    hub.cached_conversations
        .push(row("bot", ConversationKind::Bot, "Deploy bot"));
    hub.cached_conversations
        .push(row("fam", ConversationKind::Group, "Family"));
    hub.cached_conversations
        .push(row("meet", ConversationKind::MeetingChat, "Sprint"));

    let titles: Vec<String> = hub
        .group_list_rows()
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(titles, vec!["Family".to_string(), "Sprint".to_string()]);
}

#[test]
fn channels_list_shows_title_account_badge_latest_line_and_unread() {
    let work = AccountId("work".into());
    let personal = AccountId("personal".into());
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
    hub.cached_channels.push(ChannelSummary {
        id: "ops".into(),
        account_id: work,
        title: "Ops".into(),
        unread_count: 4,
        latest_line: "Deploy landed".into(),
        team_id: None,
        image: None,
    });
    hub.cached_channels.push(ChannelSummary {
        id: "family".into(),
        account_id: personal,
        title: "Family".into(),
        unread_count: 9,
        latest_line: "Dinner".into(),
        team_id: None,
        image: None,
    });
    hub.set_context_filter(ContextFilter::Work);

    let shown: Vec<(String, String, String, u32)> = hub
        .channel_list_rows()
        .into_iter()
        .map(|row| {
            (
                row.title,
                row.account_badge,
                row.latest_line,
                row.unread_count,
            )
        })
        .collect();
    assert_eq!(
        shown,
        vec![(
            "Ops".to_string(),
            "Arbeit".to_string(),
            "Deploy landed".to_string(),
            4
        )]
    );
}

#[test]
fn chats_and_groups_omit_channel_rows() {
    let account = AccountId("work".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: account.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    let row = |id: &str, kind: ConversationKind, title: &str| ConversationSummary {
        id: id.into(),
        account_id: account.clone(),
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
    hub.cached_conversations
        .push(row("ada", ConversationKind::Direct, "Ada"));
    hub.cached_conversations
        .push(row("fam", ConversationKind::Group, "Family"));
    hub.cached_channels.push(ChannelSummary {
        id: "ops".into(),
        account_id: account,
        title: "Ops".into(),
        unread_count: 2,
        latest_line: "Deploy landed".into(),
        team_id: None,
        image: None,
    });

    let chats: Vec<String> = hub
        .chat_list_rows()
        .into_iter()
        .map(|row| row.title)
        .collect();
    let groups: Vec<String> = hub
        .group_list_rows()
        .into_iter()
        .map(|row| row.title)
        .collect();
    assert_eq!(chats, vec!["Ada".to_string()]);
    assert_eq!(groups, vec!["Family".to_string()]);
}

#[test]
fn a_chat_missing_from_the_newest_page_leaves_and_an_older_chat_stays() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{ChatProvider, ProviderError, SessionHealth};

    struct ShrinkingOrg {
        account_id: AccountId,
        phase: Rc<RefCell<u8>>,
        older_open: Rc<std::cell::Cell<bool>>,
        walk: WalkAtOnce,
    }

    fn row(account: &AccountId, id: &str, title: &str) -> ConversationSummary {
        ConversationSummary {
            id: id.into(),
            account_id: account.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: title.into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }
    }

    impl ChatProvider for ShrinkingOrg {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn session_health(&self) -> SessionHealth {
            SessionHealth::Connected
        }

        fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            self.conversation_list()
        }

        fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            self.older_open.set(true);
            let phase = *self.phase.borrow();
            let mut listed = vec![row(&self.account_id, "19:ada", "Ada")];
            if phase < 2 {
                listed.push(row(&self.account_id, "19:gone", "Gone"));
            }
            Ok(listed)
        }

        fn load_more_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            self.older_open.set(false);
            *self.phase.borrow_mut() = 1;
            Ok(vec![row(&self.account_id, "19:old", "Old")])
        }

        fn has_older_conversations(&self) -> bool {
            self.older_open.get()
        }

        fn syncs_older_conversation_pages(&self) -> bool {
            true
        }

        fn has_conversation_list(&self) -> bool {
            true
        }

        fn latest_messages(&self, _: &str) -> Result<Vec<xbabel_core::ChatLine>, ProviderError> {
            Ok(Vec::new())
        }

        fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        walks_at_once!();
    }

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
    hub.set_context_filter(ContextFilter::Work);
    let phase = Rc::new(RefCell::new(0));
    hub.attach_chat_provider(Box::new(ShrinkingOrg {
        account_id: org,
        phase: Rc::clone(&phase),
        older_open: Rc::new(std::cell::Cell::new(false)),
        walk: WalkAtOnce::default(),
    }));
    hub.refresh_live_inbox();
    hub.ask_conversation_list();
    let before: Vec<_> = hub
        .visible_conversations()
        .into_iter()
        .map(|chat| chat.title.clone())
        .collect();
    assert_eq!(before, ["Ada", "Gone", "Old"]);
    *phase.borrow_mut() = 2;
    hub.refresh_live_inbox();
    let after: Vec<_> = hub
        .visible_conversations()
        .into_iter()
        .map(|chat| chat.title.clone())
        .collect();
    assert_eq!(after, ["Ada", "Old"]);
    let stored: Vec<_> = hub
        .store
        .list_conversations()
        .expect("stored")
        .into_iter()
        .map(|chat| chat.title)
        .collect();
    assert_eq!(stored, ["Ada", "Old"]);
}

#[test]
fn a_cached_chat_missing_on_the_next_walk_leaves_and_the_archive_stays() {
    use std::cell::Cell;
    use xbabel_core::{ChatProvider, ProviderError, SessionHealth};

    struct Again {
        account_id: AccountId,
        generation: Rc<Cell<u8>>,
        older_open: Rc<Cell<bool>>,
        walk: WalkAtOnce,
    }

    fn row(account: &AccountId, id: &str, title: &str) -> ConversationSummary {
        ConversationSummary {
            id: id.into(),
            account_id: account.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: title.into(),
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }
    }

    impl ChatProvider for Again {
        fn account_id(&self) -> &AccountId {
            &self.account_id
        }

        fn session_health(&self) -> SessionHealth {
            SessionHealth::Connected
        }

        fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            self.conversation_list()
        }

        fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            self.older_open.set(true);
            let mut listed = vec![row(&self.account_id, "19:ada", "Ada")];
            if self.generation.get() == 0 {
                listed.push(row(&self.account_id, "19:gone", "Gone"));
            }
            Ok(listed)
        }

        fn load_more_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
            if !self.older_open.get() {
                return Ok(Vec::new());
            }
            self.older_open.set(false);
            Ok(vec![row(&self.account_id, "19:old", "Old")])
        }

        fn has_older_conversations(&self) -> bool {
            self.older_open.get()
        }

        fn syncs_older_conversation_pages(&self) -> bool {
            true
        }

        fn has_conversation_list(&self) -> bool {
            true
        }

        fn latest_messages(&self, _: &str) -> Result<Vec<xbabel_core::ChatLine>, ProviderError> {
            Ok(Vec::new())
        }

        fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
            Ok(())
        }

        walks_at_once!();
    }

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
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("hub.sqlite");
    let generation = Rc::new(Cell::new(0));
    let older_open = Rc::new(Cell::new(false));
    {
        let store = SqliteHubStore::open(&path).expect("store");
        let mut hub = HubController::boot(config.clone(), Box::new(store)).expect("boot");
        hub.set_context_filter(ContextFilter::Work);
        hub.attach_chat_provider(Box::new(Again {
            account_id: org.clone(),
            generation: Rc::clone(&generation),
            older_open: Rc::clone(&older_open),
            walk: WalkAtOnce::default(),
        }));
        hub.refresh_live_inbox();
        hub.ask_conversation_list();
    }
    generation.set(1);
    older_open.set(false);
    let store = SqliteHubStore::open(&path).expect("reopen");
    let mut hub = HubController::boot(config, Box::new(store)).expect("reboot");
    hub.set_context_filter(ContextFilter::Work);
    hub.attach_chat_provider(Box::new(Again {
        account_id: org,
        generation,
        older_open,
        walk: WalkAtOnce::default(),
    }));
    hub.refresh_live_inbox();
    hub.ask_conversation_list();
    let titles: Vec<_> = hub
        .visible_conversations()
        .into_iter()
        .map(|chat| chat.title.clone())
        .collect();
    assert_eq!(titles, ["Ada", "Old"]);
}
