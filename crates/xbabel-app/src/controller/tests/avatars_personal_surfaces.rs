//! Hub tests for ADR-0032: a consumer **Participant** (`8:live:`) shows the same **Avatar** on
//! every surface it appears on: stream senders, the **Call** Cockpit, **Today**, and **People**.
//! The first connected Teams Personal **Account** serves it (real Personal Provider fixture).

use super::avatars_personal::{
    DIRK, DIRK_CHAT, DIRK_EMAIL, PersonalPage, dirk_request, hub_with_avatar_cache, live_personal,
    run_fetch, runtime,
};
use super::*;
use std::time::SystemTime;
use xbabel_core::{ChannelSummary, ChatLine, ConversationKind, ConversationSummary};
use xbabel_teams::org_chat::{TeamsOrgLibraryChat, org_team_photo_cache_key};

const ORG: &str = "teams-org";
const TEAM: &str = "team-guid-ops";
const CHANNEL: &str = "19:ops-general@thread.tacv2";
const GROUP: &str = "19:core-group@thread.v2";

fn group(id: &str, title: &str) -> ConversationSummary {
    ConversationSummary {
        id: id.into(),
        account_id: AccountId(ORG.into()),
        context: ContextKind::Work,
        kind: ConversationKind::Group,
        title: title.into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }
}

fn dirk_says(id: &str, body: &str) -> ChatLine {
    ChatLine::plain(id, body).with_sender(Some(DIRK), Some("Dan Sample"))
}

/// Org **Account** with one **Channel** and one Group, Dirk writing in both.
fn org_where_dirk_writes() -> TeamsOrgLibraryChat {
    TeamsOrgLibraryChat::connected_with_channels(
        AccountId(ORG.into()),
        vec![group(GROUP, "Core Group")],
        vec![ChannelSummary {
            id: CHANNEL.into(),
            account_id: AccountId(ORG.into()),
            title: "Ops / General".into(),
            unread_count: 0,
            latest_line: String::new(),
            team_id: Some(TEAM.into()),
            image: None,
        }],
    )
    .with_conversation_messages(
        CHANNEL,
        vec![dirk_says("c1", "Deploy läuft")],
        1_700_000_000,
    )
    .with_conversation_messages(GROUP, vec![dirk_says("g1", "Servus")], 1_700_000_010)
}

#[test]
fn hub_queues_consumer_stream_sender_against_personal_account_and_shows_his_photo_not_the_logo() {
    let runtime = runtime();
    let page = PersonalPage::photo().without_directs();
    let (mut hub, _dir) = hub_with_avatar_cache();
    let now = SystemTime::now();
    let logo = hub
        .avatar_cache()
        .store(&org_team_photo_cache_key(TEAM), b"LOGO", "image/png", now)
        .expect("store team logo")
        .to_string_lossy()
        .into_owned();
    hub.attach_org_library_chat(org_where_dirk_writes());
    hub.attach_personal_library_chat(live_personal(&runtime, &page));
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Channels);
    hub.open_channel(CHANNEL).expect("open channel");
    hub.settle_open_history();

    let pending = hub.take_pending_avatar_fetches(now);
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].source, dirk_request());
    assert!(run_fetch(&mut hub, &pending[0], now));

    let channel = hub.prepared_stream().expect("channel stream");
    assert_eq!(channel.header_image.as_deref(), Some(logo.as_str()));
    let sender = channel.messages[0]
        .sender_image
        .clone()
        .expect("Dirk's line resolves to his photo");
    assert_eq!(std::fs::read(&sender).expect("photo"), b"JPG!".to_vec());

    hub.set_section(HubSection::Groups);
    hub.open_conversation(GROUP).expect("open group");
    hub.settle_open_history();
    let group = hub.prepared_stream().expect("group stream");
    assert_eq!(
        group.messages[0].sender_image.as_deref(),
        Some(sender.as_str())
    );
    assert!(hub.take_pending_avatar_fetches(now).is_empty());
}

#[test]
fn hub_queues_consumer_call_participant_and_shows_his_photo_on_tile_and_chip() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_core::{CallEvent, CallMediaSurface, CallTile, Participant};
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};

    let runtime = runtime();
    let page = PersonalPage::photo().without_directs();
    let (mut hub, _dir) = hub_with_avatar_cache();
    let now = SystemTime::now();
    let org = AccountId(ORG.into());
    hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
        org.clone(),
        vec![group(GROUP, "Core Group")],
    ));
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        org.clone(),
        FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
    ));
    hub.attach_personal_library_chat(live_personal(&runtime, &page));
    hub.refresh_live_inbox();
    hub.place_call(GROUP).expect("group call");
    let tile = |id: &str, name: &str| CallTile {
        participant: Participant {
            id: id.into(),
            display_name: name.into(),
            email: None,
        },
    };
    hub.apply_call_event(
        org,
        CallEvent::Media(CallMediaSurface {
            tiles: vec![
                tile(DIRK, "Dan Sample"),
                tile("28:concierge-bot", "Concierge"),
            ],
            shared_screen: None,
        }),
    );

    let pending = hub.take_pending_avatar_fetches(now);
    assert_eq!(pending.len(), 1, "Dirk alone; the bot is never queued");
    assert_eq!(pending[0].source, dirk_request());
    assert!(run_fetch(&mut hub, &pending[0], now));

    let stage = hub.call_stage_view_model().expect("call stage");
    let tile_image = stage.remote_tiles[0]
        .image
        .clone()
        .expect("Dirk's camera-off tile resolves to his photo");
    assert_eq!(std::fs::read(&tile_image).expect("photo"), b"JPG!".to_vec());
    assert_eq!(stage.remote_tiles[1].image, None);
    let chips = hub.call_cockpit_mails(1_700_000_000).participant_chips;
    assert_eq!(chips[0].image.as_deref(), Some(tile_image.as_str()));
    assert_eq!(chips[1].image, None);
    assert!(hub.take_pending_avatar_fetches(now).is_empty());
}

#[test]
fn hub_shows_the_chat_row_photo_of_a_consumer_direct_on_its_today_unread_row() {
    let runtime = runtime();
    let page = PersonalPage::photo();
    let (mut hub, _dir) = hub_with_avatar_cache();
    let now = SystemTime::now();
    hub.attach_personal_library_chat(live_personal(&runtime, &page));
    hub.refresh_live_inbox();
    let pending = hub.take_pending_avatar_fetches(now);
    assert_eq!(pending.len(), 1);
    assert!(run_fetch(&mut hub, &pending[0], now));

    hub.set_section(HubSection::Chats);
    let row_image = hub
        .chat_list_rows()
        .into_iter()
        .find(|row| row.conversation_id == DIRK_CHAT)
        .and_then(|row| row.image)
        .expect("the Chats row resolves to the stored photo");
    let unread = hub.today_unread_column();
    let today = unread
        .rows
        .iter()
        .find(|row| row.conversation_id == DIRK_CHAT)
        .expect("Dirk's Direct is unread on Today");
    assert_eq!(today.image.as_deref(), Some(row_image.as_str()));
}

#[test]
fn hub_shows_the_stored_participant_photo_for_a_person_of_a_consumer_direct_on_people() {
    use xbabel_core::AddressBookEntry;

    let runtime = runtime();
    let page = PersonalPage::photo();
    let (mut hub, _dir) = hub_with_avatar_cache();
    let now = SystemTime::now();
    hub.attach_personal_library_chat(live_personal(&runtime, &page));
    hub.refresh_live_inbox();
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "outlook-dirk".into(),
            display_name: "Dan Sample".into(),
            emails: vec![DIRK_EMAIL.into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Personal,
        }]);

    let mut pending = hub.take_pending_avatar_fetches(now);
    pending.sort_by(|a, b| a.cache_key.cmp(&b.cache_key));
    assert_eq!(pending.len(), 2, "Dirk's MRI and his email");
    assert_eq!(pending[0].source, dirk_request());
    assert!(run_fetch(&mut hub, &pending[0], now));
    assert!(
        matches!(
            pending[1].source,
            AvatarFetchSource::GraphUserByEmail { .. }
        ),
        "{:?}",
        pending[1].source
    );
    // Graph has no mailbox photo for a consumer identity.
    assert!(!hub.apply_avatar_fetch_result(&pending[1], Ok(None), now));

    let rows = hub.personen_list();
    let dirk = rows
        .iter()
        .find(|row| row.display_name == "Dan Sample")
        .expect("Dirk on People");
    let image = dirk
        .image
        .clone()
        .expect("People shows the stored Participant photo");
    assert_eq!(std::fs::read(&image).expect("photo"), b"JPG!".to_vec());
    let person_id = dirk.person_id.clone();
    hub.choose_personen_row(&person_id, 1_700_000_000);
    let sheet = hub.person_sheet().expect("person sheet");
    assert_eq!(sheet.image.as_deref(), Some(image.as_str()));
}

/// `true` when one `obsidian_avatar(` call in `source` takes `image: {image}` as its prop.
fn shared_avatar_takes(source: &str, image: &str) -> bool {
    let prop = format!("image: {image}");
    source
        .split("obsidian_avatar(")
        .skip(1)
        .any(|call| call.chars().take(400).collect::<String>().contains(&prop))
}

#[test]
fn personen_rows_hand_the_hub_image_to_the_row_card_avatar() {
    let people = include_str!("../../ui_people.rs");
    assert!(people.contains("self.hub.personen_search_rows()"));
    assert!(people.contains("obsidian_row_card("));
    assert!(people.contains("image: row.image,"));
    let row_card = include_str!("../../ui_calendar/row_card.rs");
    assert!(shared_avatar_takes(row_card, "card.image.as_deref()"));
}

#[test]
fn every_consumer_avatar_surface_hands_the_hub_image_to_the_shared_avatar_component() {
    let surfaces = [
        (
            "ui_calendar/chat_thread.rs",
            include_str!("../../ui_calendar/chat_thread.rs"),
            "self.hub.prepared_stream()",
            "item.sender_image.as_deref()",
        ),
        (
            "ui_call_cockpit/media.rs",
            include_str!("../../ui_call_cockpit/media.rs"),
            "self.hub.call_stage_view_model()",
            "tile.image.as_deref()",
        ),
        (
            "ui_call_cockpit/widgets.rs",
            include_str!("../../ui_call_cockpit/widgets.rs"),
            "self.hub.call_cockpit_mails(",
            "chip.image.as_deref()",
        ),
        (
            "ui_call_cockpit/widgets.rs",
            include_str!("../../ui_call_cockpit/widgets.rs"),
            "self.hub.call_cockpit_kalender(",
            "chip.image.as_deref()",
        ),
        (
            "ui_calendar/today_reply_rows.rs",
            include_str!("../../ui_calendar/today_reply_rows.rs"),
            "self.hub.today_unread_column()",
            "row.image.as_deref()",
        ),
        (
            "ui_people.rs",
            include_str!("../../ui_people.rs"),
            "self.hub.person_sheet()",
            "sheet.image.as_deref()",
        ),
    ];
    for (file, source, controller_call, image) in surfaces {
        assert!(
            source.contains(controller_call),
            "{file} calls {controller_call}"
        );
        assert!(
            shared_avatar_takes(source, image),
            "{file} hands {image} to obsidian_avatar"
        );
    }
}
