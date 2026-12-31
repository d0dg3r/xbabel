//! The dev fixtures through the **Hub**: attach as a live **Session** would, then the screen state.

use super::super::*;
use xbabel_core::{MessagePart, VideoKey};
use xbabel_store::SqliteHubStore;

const NOW: i64 = 1_765_368_000; // 2025-12-10 12:00 UTC, a Wednesday noon.

fn org_config() -> HubConfig {
    HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("teams:org:1".into()),
            display_name: "Example Corp".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    }
}

fn hub_with(config: HubConfig) -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    HubController::boot(config, Box::new(store)).expect("boot")
}

fn chat_open(hub: &mut HubController) {
    hub.attach_dev_fixtures(Some("chat-open"), NOW);
    hub.apply_named_screen_state(Some("chat-open"));
}

#[test]
fn chat_open_shows_annas_direct_conversation_with_the_inspector_in_chats() {
    let mut hub = hub_with(org_config());
    chat_open(&mut hub);
    let open = hub
        .open_thread()
        .expect("open Conversation")
        .conversation_id
        .clone();
    let anna = hub
        .visible_conversations()
        .into_iter()
        .find(|chat| chat.id == open)
        .expect("open row in the list")
        .clone();
    assert_eq!(hub.section(), HubSection::Chats);
    assert_eq!(
        (
            anna.title.as_str(),
            anna.kind,
            anna.direct_participant_email.as_deref()
        ),
        (
            "Anna Example",
            ConversationKind::Direct,
            Some("anna@example.com")
        )
    );
    assert!(hub.context_inspector_open());
}

#[test]
fn today_stream_shows_annas_conversation_beside_the_companion() {
    let mut hub = hub_with(org_config());
    hub.attach_dev_fixtures(Some("today-stream"), NOW);
    hub.apply_named_screen_state(Some("today-stream"));
    assert_eq!(hub.section(), HubSection::Today);
    assert!(hub.today_companion_visible());
    assert!(!hub.context_inspector_open());
}

#[test]
fn chat_open_stream_holds_a_reaction_a_quoted_reply_a_code_block_and_a_link() {
    let mut hub = hub_with(org_config());
    chat_open(&mut hub);
    let lines = &hub.open_thread().expect("open Conversation").lines;
    let parts: Vec<&MessagePart> = lines.iter().flat_map(|line| &line.parts).collect();
    assert!(
        lines.len() >= 8,
        "about eight messages, got {}",
        lines.len()
    );
    assert!(
        parts
            .iter()
            .any(|part| matches!(part, MessagePart::Reaction { .. }))
    );
    assert!(lines.iter().any(|line| line.body.starts_with("> ")));
    assert_eq!(hub.open_code_blocks().len(), 1);
    assert!(
        lines
            .iter()
            .any(|line| line.body.contains("https://example.com/"))
    );
}

fn first_message_after_chat_open(language: InterfaceLanguage) -> String {
    let config = HubConfig {
        interface_language: Some(language),
        ..org_config()
    };
    let mut hub = hub_with(config);
    // The shell start resolves the saved language before it attaches the dev fixtures.
    hub.resolve_interface_language("");
    chat_open(&mut hub);
    hub.open_thread().expect("open Conversation").lines[0]
        .body
        .clone()
}

#[test]
fn chat_open_fixture_messages_are_english_for_an_english_hub() {
    assert_eq!(
        first_message_after_chat_open(InterfaceLanguage::English),
        "Good morning! Are we still on for the Northern Lights review at ten?"
    );
}

#[test]
fn chat_open_fixture_messages_are_german_for_a_german_hub() {
    assert_eq!(
        first_message_after_chat_open(InterfaceLanguage::German),
        "Guten Morgen! Bleibt es bei der Nordlicht-Besprechung um zehn?"
    );
}

#[test]
fn chat_open_writes_nothing_to_the_config_or_the_store() {
    super::super::screen_state::tests::assert_screen_state_writes_nothing(
        org_config(),
        "chat-open",
        |hub| hub.attach_dev_fixtures(Some("chat-open"), NOW),
    );
}

#[test]
fn chat_open_without_a_teams_org_account_attaches_nothing_and_keeps_today() {
    let config = HubConfig {
        launch_section: xbabel_core::HubLaunchSection::Calls,
        ..HubConfig::default()
    };
    let mut hub = hub_with(config);
    chat_open(&mut hub);
    assert_eq!(
        (hub.section(), hub.open_thread().is_none()),
        (HubSection::Today, true)
    );
    assert_eq!(hub.hub_launch_section(), HubSection::Calls);
}

fn call_cockpit(hub: &mut HubController) {
    hub.attach_dev_fixtures(Some("call-cockpit"), NOW);
    hub.apply_named_screen_state(Some("call-cockpit"));
}

#[test]
fn call_cockpit_connects_a_one_to_one_call_with_anna_on_the_teams_org_account() {
    let mut hub = hub_with(org_config());
    call_cockpit(&mut hub);
    let banner = hub.call_banner().expect("Call banner").clone();
    let conversation = hub
        .active_call_conversation_id()
        .expect("Call Conversation")
        .to_owned();
    let anna = hub
        .visible_conversations()
        .into_iter()
        .find(|chat| chat.id == conversation)
        .expect("Call Conversation in the list")
        .clone();
    assert_eq!(
        (banner.account_id, banner.state, hub.section()),
        (
            AccountId("teams:org:1".into()),
            CallState::Connected,
            HubSection::Calls
        )
    );
    assert_eq!(
        (anna.title.as_str(), anna.kind),
        ("Anna Example", ConversationKind::Direct)
    );
}

#[test]
fn call_cockpit_shows_anna_with_her_camera_off() {
    let mut hub = hub_with(org_config());
    call_cockpit(&mut hub);
    let stage = hub.call_stage_view_model().expect("Call surface");
    let tiles: Vec<(&str, bool)> = stage
        .remote_tiles
        .iter()
        .map(|tile| (tile.display_name.as_str(), tile.has_video))
        .collect();
    assert_eq!(
        (hub.active_call_camera(), tiles),
        (false, vec![("Anna Example", false)])
    );
}

/// A stored widget layout with the «Calendar» companion widget closed.
fn calendar_closed_config() -> HubConfig {
    let mut config = org_config();
    config.call_cockpit.kalender.open = false;
    config
}

#[test]
fn call_cockpit_docks_the_calendar_companion_widget() {
    let mut hub = hub_with(calendar_closed_config());
    call_cockpit(&mut hub);
    let view = hub.call_cockpit_view();
    let docked = [view.bottom, view.right_top, view.right_bottom]
        .into_iter()
        .flatten()
        .any(|panel| panel.widget == xbabel_core::CompanionWidget::Kalender);
    assert!(docked, "Calendar widget docked");
}

#[test]
fn call_cockpit_writes_nothing_to_the_config_or_the_store() {
    super::super::screen_state::tests::assert_screen_state_writes_nothing(
        calendar_closed_config(),
        "call-cockpit",
        |hub| hub.attach_dev_fixtures(Some("call-cockpit"), NOW),
    );
}

#[test]
fn a_widget_click_after_call_cockpit_saves_the_layout_the_user_sees() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("config.toml");
    let config = calendar_closed_config();
    xbabel_store::save_config(&path, &config).expect("store config");
    let mut hub = HubController::boot_with_secrets(
        config,
        Some(path.clone()),
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
        Box::new(xbabel_store::InMemorySecretStore::default()),
    )
    .expect("boot");
    call_cockpit(&mut hub);
    hub.move_cockpit_widget(
        xbabel_core::CompanionWidget::Mails,
        xbabel_core::CockpitSlot::Bottom,
    )
    .expect("move");
    let stored = xbabel_store::load_config(&path).expect("stored configuration");
    let placement = |slot, open| xbabel_core::WidgetPlacement { slot, open };
    assert_eq!(
        stored.call_cockpit,
        xbabel_core::CallCockpitLayout {
            chat: placement(xbabel_core::CockpitSlot::RightTop, true),
            mails: placement(xbabel_core::CockpitSlot::Bottom, true),
            kalender: placement(xbabel_core::CockpitSlot::RightBottom, true),
        }
    );
}

#[test]
fn clicking_the_pill_of_the_calendar_widget_call_cockpit_docked_closes_it() {
    let mut hub = hub_with(calendar_closed_config());
    call_cockpit(&mut hub);
    let open = hub
        .toggle_cockpit_widget(xbabel_core::CompanionWidget::Kalender)
        .expect("toggle");
    let pill_open = hub.call_cockpit_view().pills[2].open;
    assert_eq!((open, pill_open), (false, false));
}

/// A computer that records each **Call** sound it is asked to play. It opens no sound card.
struct ListeningComputer {
    played: std::rc::Rc<std::cell::RefCell<Vec<CallSound>>>,
}

impl ComputerCallDeviceSource for ListeningComputer {
    fn list(&mut self) -> ComputerCallDeviceList {
        ComputerCallDeviceList {
            microphones: Vec::new(),
            monitors_of_outputs: Vec::new(),
            speakers: Vec::new(),
            cameras: Vec::new(),
        }
    }

    fn play_call_sound(&mut self, playback: &CallSoundPlayback) {
        self.played.borrow_mut().push(playback.sound);
    }
}

#[test]
fn call_cockpit_requests_no_ringtone_and_no_call_tone() {
    let mut hub = hub_with(org_config());
    let played = std::rc::Rc::default();
    hub.install_computer_call_devices(Box::new(ListeningComputer {
        played: std::rc::Rc::clone(&played),
    }));
    call_cockpit(&mut hub);
    assert_eq!(
        (hub.call_banner().map(|banner| banner.state), played.take()),
        (Some(CallState::Connected), Vec::new())
    );
}

/// The live event channel of `main.rs`, as the **Hub** gets it from its Teams bridge.
struct LiveChannelBridge {
    sender: tokio::sync::mpsc::UnboundedSender<super::super::session_lifecycle::LiveTeamsEvent>,
}

impl super::super::session_lifecycle::LiveTeamsBridge for LiveChannelBridge {
    fn attach_session(&mut self, _spec: &TeamsSessionSpec, _port: u16) {}
    fn persist_msal_key(&mut self, _account_id: &AccountId) {}
    fn detach_session(&mut self, _account_id: &AccountId) {}
    fn live_event_sender(
        &self,
    ) -> Option<tokio::sync::mpsc::UnboundedSender<super::super::session_lifecycle::LiveTeamsEvent>>
    {
        Some(self.sender.clone())
    }
}

struct KeepDropped;

impl crate::call_pictures::ImageDropHook for KeepDropped {
    fn drop_image(&mut self, _image: std::sync::Arc<gpui_kit::RenderImage>) {}
}

#[test]
fn call_load_delivers_three_cameras_and_a_screen_share_to_flush_call_pictures() {
    let mut hub = hub_with(org_config());
    let (sender, receiver) = tokio::sync::mpsc::unbounded_channel();
    hub.attach_live_teams_bridge(Box::new(LiveChannelBridge { sender }), receiver);
    hub.attach_dev_fixtures(Some("call-load"), NOW);
    hub.apply_named_screen_state(Some("call-load"));
    let expected = [
        VideoKey::Participant("dev-fixture:person:anna-example".into()),
        VideoKey::Participant("dev-fixture:person:ben-sample".into()),
        VideoKey::Participant("dev-fixture:person:clara-test".into()),
        VideoKey::Screen,
    ];
    let mut pictures = crate::call_pictures::CallPictures::default();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    let mut live = Vec::new();
    while std::time::Instant::now() < deadline {
        hub.pump_live_teams_events();
        let now = std::time::Instant::now();
        hub.flush_call_pictures(&mut pictures, now, &mut KeepDropped);
        live = expected
            .iter()
            .filter(|key| pictures.live(key, now).is_some())
            .cloned()
            .collect();
        if live.len() == expected.len() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert_eq!(live, expected.to_vec());
}

#[test]
fn calendar_week_opens_the_calendar_in_the_week_view() {
    let mut hub = hub_with(org_config());
    hub.apply_named_screen_state(Some("calendar-week"));
    assert_eq!(
        (hub.section(), hub.calendar_view()),
        (HubSection::Calendar, CalendarView::Week)
    );
}

#[test]
fn calendar_week_pins_the_calendar_clock_to_noon_of_the_hub_day() {
    let mut hub = hub_with(HubConfig {
        time_zone: "Europe/Zurich".into(),
        ..org_config()
    });
    hub.apply_named_screen_state(Some("calendar-week"));
    let reading = |secs| chrono::DateTime::from_timestamp(secs, 0).expect("reading");
    // 08:10 and 23:50 in Zurich on 2025-12-10; noon there is 11:00 UTC.
    let pinned: Vec<i64> = [1_765_350_600, 1_765_407_000]
        .into_iter()
        .map(|secs| hub.calendar_clock(reading(secs)).timestamp())
        .collect();
    assert_eq!(pinned, vec![1_765_364_400, 1_765_364_400]);
}

#[test]
fn a_failed_live_session_of_the_fixture_account_shows_no_status_error() {
    let mut hub = hub_with(org_config());
    chat_open(&mut hub);
    hub.apply_live_teams_event(LiveTeamsEvent::SessionFailed {
        account_id: AccountId("teams:org:1".into()),
        message: "browser protocol error: page script failed".into(),
    });
    assert_eq!(hub.shown_status_error(), None);
}

#[test]
fn screen_state_palette_leaves_the_pending_palette_query_anna() {
    let mut hub = hub_with(HubConfig::default());
    hub.apply_named_screen_state(Some("palette"));
    assert_eq!(hub.take_pending_palette_query().as_deref(), Some("Anna"));
}

#[test]
fn the_pending_palette_query_is_gone_after_one_take() {
    let mut hub = hub_with(HubConfig::default());
    hub.apply_named_screen_state(Some("palette"));
    let _ = hub.take_pending_palette_query();
    assert_eq!(hub.take_pending_palette_query(), None);
}

#[test]
fn the_palette_search_for_the_pending_query_finds_anna_as_a_person() {
    let mut hub = hub_with(HubConfig::default());
    hub.person_mail_index_mut()
        .ingest_address_book(vec![xbabel_core::AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Anna Example".into(),
            emails: vec!["anna@example.com".into()],
            phones: Vec::new(),
            context: ContextKind::Work,
            image: None,
        }]);
    hub.apply_named_screen_state(Some("palette"));
    let query = hub.take_pending_palette_query().expect("pending query");
    let people: Vec<String> = hub
        .search_palette(&query)
        .expect("palette")
        .into_iter()
        .filter_map(|item| match item {
            PaletteItem::Person { title, .. } => Some(title),
            _ => None,
        })
        .collect();
    assert_eq!(people, vec!["Anna Example".to_string()]);
}

#[test]
fn applying_the_palette_screen_state_writes_nothing() {
    super::super::screen_state::tests::assert_screen_state_writes_nothing(
        HubConfig::default(),
        "palette",
        |_| {},
    );
}
