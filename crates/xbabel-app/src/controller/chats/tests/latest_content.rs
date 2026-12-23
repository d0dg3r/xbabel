//! What a list row says when its last message has no words.

use super::*;
use xbabel_core::{ChannelSummary, LatestContent, MessagePart};

const KINDS: [(LatestContent, &str, &str); 3] = [
    (LatestContent::Picture, "Bild", "Image"),
    (LatestContent::File, "Datei", "File"),
    (
        LatestContent::Deleted,
        "Gelöschte Nachricht",
        "Deleted message",
    ),
];

fn org_hub() -> (HubController, AccountId) {
    let id = AccountId("teams:org:1".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: id.clone(),
            display_name: "Work".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = xbabel_store::SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.set_context_filter(ContextFilter::Work);
    (hub, id)
}

fn ada(account_id: &AccountId, latest_line: &str) -> ConversationSummary {
    ConversationSummary {
        id: "ada".into(),
        account_id: account_id.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 1,
        latest_line: latest_line.into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }
}

#[test]
fn a_row_says_what_a_message_without_words_is() {
    let (mut hub, work) = org_hub();
    for (kind, german, english) in KINDS {
        hub.cached_conversations = vec![ada(&work, kind.latest_line())];
        hub.cached_channels = vec![ChannelSummary {
            id: "ops".into(),
            account_id: work.clone(),
            title: "Ops".into(),
            unread_count: 0,
            latest_line: kind.latest_line().into(),
            team_id: None,
            image: None,
        }];
        for (language, word, own) in [
            (InterfaceLanguage::German, german, format!("Du: {german}")),
            (
                InterfaceLanguage::English,
                english,
                format!("You: {english}"),
            ),
        ] {
            hub.set_interface_language(language).expect("language");
            assert_eq!(hub.chat_list_rows()[0].preview, word);
            assert_eq!(hub.channel_list_rows()[0].latest_line, word);
            assert_eq!(hub.today_unread_column().rows[0].latest_line, word);
            hub.cached_conversations[0].latest_from_self = true;
            assert_eq!(hub.chat_list_rows()[0].preview, own);
            hub.cached_conversations[0].latest_from_self = false;
        }
    }
}

#[test]
fn the_filter_finds_the_word_the_row_shows() {
    let (mut hub, work) = org_hub();
    hub.set_interface_language(InterfaceLanguage::German)
        .expect("language");
    hub.cached_conversations = vec![ada(&work, LatestContent::Picture.latest_line())];
    hub.set_section(HubSection::Chats);
    hub.set_chat_filter_query("bild");
    assert_eq!(hub.chat_list_rows().len(), 1);
    hub.set_chat_filter_query("picture");
    assert!(hub.chat_list_rows().is_empty());
}

fn live(hub: &mut HubController, work: &AccountId, new: bool, line: ChatLine) {
    use xbabel_teams::teams_engine::chatsvc::{EventKind, MessageEvent};
    let event = MessageEvent {
        kind: if new {
            EventKind::NewMessage
        } else {
            EventKind::MessageUpdate
        },
        conversation_id: Some("ada".into()),
        message_id: Some(line.id.clone()),
        resource_type: "NewMessage".into(),
        received_at: chrono::DateTime::from_timestamp(1_700_000_009, 0).expect("time"),
    };
    hub.apply_org_realtime_message(work, &event, Some(line));
}

#[test]
fn a_row_without_a_latest_line_stays_empty() {
    let (mut hub, work) = org_hub();
    // This is how a system message is reported.
    hub.cached_conversations = vec![ada(&work, "")];
    hub.cached_conversations[0].latest_from_self = true;
    assert_eq!(hub.chat_list_rows()[0].preview, "");
}

fn sent_at(id: &str, body: &str, secs: i64) -> ChatLine {
    let mut line = ChatLine::plain(id, body);
    line.sent_epoch_secs = Some(secs);
    line
}

#[test]
fn an_update_changes_the_row_only_for_the_newest_message() {
    let (mut hub, work) = org_hub();
    hub.set_interface_language(InterfaceLanguage::German)
        .expect("language");
    hub.cached_conversations = vec![ada(&work, "")];
    let old = sent_at("1", "see you at 9", 100);
    let newest = sent_at("2", "ok", 200).with_from_self(true);
    live(&mut hub, &work, true, old.clone());
    live(&mut hub, &work, true, newest.clone());

    live(&mut hub, &work, false, old);
    assert_eq!(hub.chat_list_rows()[0].preview, "Du: ok");

    let mut gone = newest;
    gone.body.clear();
    gone.deleted = true;
    live(&mut hub, &work, false, gone);
    assert_eq!(hub.chat_list_rows()[0].preview, "Du: Gelöschte Nachricht");
}

#[test]
fn a_picture_that_arrives_live_replaces_the_old_line() {
    let (mut hub, work) = org_hub();
    hub.set_interface_language(InterfaceLanguage::German)
        .expect("language");
    hub.cached_conversations = vec![ada(&work, "see you")];
    let mut picture = ChatLine::plain("2", "").with_from_self(true);
    picture.parts = vec![MessagePart::Image {
        url: "https://example.com/a.png".into(),
        alt: String::new(),
    }];
    live(&mut hub, &work, true, picture.clone());
    assert_eq!(hub.chat_list_rows()[0].preview, "Du: Bild");

    live(&mut hub, &work, true, ChatLine::plain("3", "nice"));
    assert_eq!(hub.chat_list_rows()[0].preview, "nice");

    // A reaction to the older picture, or its deletion, is not the latest message.
    // Neither is one from before the start, which the Hub does not hold.
    live(&mut hub, &work, false, picture.clone());
    picture.id = "1".into();
    live(&mut hub, &work, false, picture.clone());
    picture.deleted = true;
    live(&mut hub, &work, false, picture);
    assert_eq!(hub.chat_list_rows()[0].preview, "nice");
}
