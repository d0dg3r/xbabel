//! A click on a link to a Teams message in the open stream (hub-upstream-ui-ports ticket 13).

use super::stream_scroll::{Stream, messages};
use super::*;
use gpui::TestAppContext;
use xbabel_core::{InterfaceLanguage, RecordingUrlOpener};

pub(super) const DIRECT: &str = "19:ada@unq.gbl.spaces";
pub(super) const GROUP: &str = "19:ops@thread.v2";
pub(super) const CHANNEL: &str = "19:eng@thread.tacv2";

/// Both Teams **Account**s list the same three rows, each with messages 0 to 59, of
/// which 5 is deleted; the Direct of
/// `open_on` is open.
pub(super) fn hub_on(open_on: &str, health: SessionHealth) -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("English");
    let mut history = messages(0, 60);
    history[5].deleted = true;
    for (account, context) in [
        ("teams-org", ContextKind::Work),
        ("teams-personal", ContextKind::Personal),
    ] {
        let row = |id, title, kind| archive_summary(account, context, id, title, kind);
        hub.attach_blocking_chat_provider(Box::new(FakeChat {
            account_id: AccountId(account.into()),
            health,
            conversations: Ok(vec![
                row(DIRECT, "Ada", ConversationKind::Direct),
                row(GROUP, "Ops", ConversationKind::Group),
            ]),
            messages: Ok(history.clone()),
            send_error: None,
        }));
    }
    hub.refresh_live_inbox();
    for account in ["teams-org", "teams-personal"] {
        hub.cached_channels.push(ChannelSummary {
            id: CHANNEL.into(),
            account_id: AccountId(account.into()),
            title: "Engineering".into(),
            unread_count: 0,
            latest_line: String::new(),
            team_id: None,
            image: None,
        });
    }
    hub.set_section(HubSection::Chats);
    if health == SessionHealth::Connected {
        hub.open_account_conversation(&AccountId(open_on.into()), DIRECT)
            .expect("open");
        hub.settle_open_history();
    }
    hub
}

fn hub() -> HubController {
    hub_on("teams-org", SessionHealth::Connected)
}

fn link(conversation: &str, message: &str) -> String {
    format!("https://teams.microsoft.com/l/message/{conversation}/{message}?tenantId=t")
}

/// Clicks `target` and returns what reached the browser.
fn click(hub: &mut HubController, target: &str) -> Vec<String> {
    let opener = RecordingUrlOpener::default();
    hub.open_stream_link(target, &opener);
    opener.urls()
}

fn open_id(hub: &HubController) -> Option<&str> {
    hub.open_thread().map(|open| open.conversation_id.as_str())
}

#[test]
fn a_link_to_a_listed_conversation_opens_it_and_no_browser() {
    let mut hub = hub();
    assert_eq!(click(&mut hub, &link(GROUP, "7")), [""; 0]);
    assert_eq!(open_id(&hub), Some(GROUP));
    assert_eq!(hub.section(), HubSection::Groups);
}

#[test]
fn a_link_to_a_listed_channel_opens_it_and_no_browser() {
    let mut hub = hub();
    assert_eq!(click(&mut hub, &link(CHANNEL, "7")), [""; 0]);
    assert_eq!(open_id(&hub), Some(CHANNEL));
    assert_eq!(hub.section(), HubSection::Channels);
}

#[test]
fn the_account_of_the_open_conversation_wins_when_several_list_the_target() {
    for account in ["teams-org", "teams-personal"] {
        for target in [GROUP, CHANNEL] {
            let mut hub = hub_on(account, SessionHealth::Connected);
            click(&mut hub, &link(target, "7"));
            assert_eq!(open_id(&hub), Some(target));
            let opened = hub.selected_conversation_account.as_ref();
            assert_eq!(opened.map(|id| id.0.as_str()), Some(account), "{target}");
        }
    }
}

#[test]
fn a_message_goes_out_on_the_account_whose_channel_a_link_opened() {
    let mut hub = hub_on("teams-personal", SessionHealth::Connected);
    click(&mut hub, &link(CHANNEL, "7"));
    let shown = hub.open_composer_identity().expect("identity");
    assert_eq!(shown.account_provider, "Privat · Teams Personal");
    assert_eq!(
        hub.account_on_open_icon(CHANNEL),
        Some(AccountId("teams-personal".into()))
    );
}

#[test]
fn a_conversation_the_hub_does_not_list_opens_in_the_browser() {
    let mut hub = hub();
    let target = link("19:other@thread.v2", "7");
    assert_eq!(click(&mut hub, &target), [target.as_str()]);
    assert_eq!(open_id(&hub), Some(DIRECT));
}

#[test]
fn a_conversation_whose_account_cannot_open_it_opens_in_the_browser() {
    let mut hub = hub_on("teams-org", SessionHealth::NeedsSignIn);
    let target = link(GROUP, "7");
    assert_eq!(click(&mut hub, &target), [target.as_str()]);
    assert_eq!(open_id(&hub), None);
}

#[test]
fn a_teams_link_to_no_message_opens_in_the_browser() {
    let mut hub = hub();
    let target = "https://teams.microsoft.com/l/meetup-join/19%3ameeting_a%40thread.v2/0";
    assert_eq!(click(&mut hub, target), [target]);
}

#[test]
fn the_stream_scrolls_to_the_linked_message_once_its_history_is_loaded() {
    let mut app = TestAppContext::single();
    let mut stream = Stream::on(&mut app, hub());
    stream.change(|hub| {
        click(hub, &link(GROUP, "20"));
    });
    stream.change(|hub| hub.settle_open_history());
    assert!(stream.shows(20));
    assert!(!stream.shows(59));
    stream.lines(|lines| lines.extend(messages(60, 63)));
    assert!(stream.shows(20), "and stays there");
}

#[test]
fn a_link_into_the_open_conversation_scrolls_there() {
    let mut app = TestAppContext::single();
    let mut stream = Stream::on(&mut app, hub());
    assert!(stream.shows(59));
    stream.change(|hub| {
        click(hub, &link(DIRECT, "20"));
    });
    assert!(stream.shows(20));
    stream.change(|hub| hub.settle_open_history());
    stream.wheel(-5000.);
    assert!(stream.shows(59), "the reader is free to leave it");
}

#[test]
fn a_message_outside_the_loaded_history_is_named_and_the_conversation_stays_open() {
    let mut hub = hub();
    click(&mut hub, &link(GROUP, "999"));
    assert_eq!(hub.shown_status_error(), None, "it still loads");
    hub.settle_open_history();
    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some("The linked message is not in the loaded history.")
    );
    assert_eq!(open_id(&hub), Some(GROUP));
}

#[test]
fn a_deleted_message_counts_as_not_in_the_history() {
    let mut hub = hub();
    click(&mut hub, &link(GROUP, "5"));
    hub.settle_open_history();
    assert!(hub.shown_status_error().is_some());
}

#[test]
fn an_open_from_the_list_shows_the_newest_message_after_an_unfinished_link() {
    let mut app = TestAppContext::single();
    let mut stream = Stream::on(&mut app, hub());
    stream.change(|hub| {
        click(hub, &link(GROUP, "20"));
        hub.open_account_conversation(&AccountId("teams-org".into()), GROUP)
            .expect("open");
    });
    stream.change(|hub| hub.settle_open_history());
    assert!(stream.shows(59));
}

#[test]
fn the_same_conversation_on_another_account_takes_no_position_over() {
    let mut app = TestAppContext::single();
    let mut stream = Stream::on(&mut app, hub());
    stream.wheel(400.);
    stream.change(|hub| {
        hub.open_account_conversation(&AccountId("teams-personal".into()), DIRECT)
            .expect("open");
        hub.settle_open_history();
    });
    assert!(stream.shows(59));
}

#[test]
fn opening_the_open_conversation_again_shows_its_newest_message() {
    let mut app = TestAppContext::single();
    let mut stream = Stream::on(&mut app, hub());
    stream.wheel(400.);
    stream.change(|hub| hub.set_section(HubSection::Today));
    stream.change(|hub| {
        hub.open_today_unread(&AccountId("teams-org".into()), DIRECT)
            .expect("open")
    });
    assert!(stream.shows(59));
}

/// The list of the second **Account** can land first. Its row of the same id has loaded nothing.
#[test]
fn opening_it_again_stays_on_its_account_when_the_other_one_is_listed_first() {
    let mut app = TestAppContext::single();
    let mut stream = Stream::on(&mut app, hub());
    stream.change(|hub| {
        hub.cached_conversations
            .sort_by_key(|chat| chat.account_id.0 != "teams-personal");
        hub.set_section(HubSection::Today);
    });
    stream.change(|hub| {
        hub.open_today_unread(&AccountId("teams-org".into()), DIRECT)
            .expect("open")
    });
    assert!(stream.shows(59));
}

#[test]
fn an_opened_channel_shows_its_newest_message() {
    let mut app = TestAppContext::single();
    let mut stream = Stream::on(&mut app, hub());
    stream.change(|hub| {
        hub.open_channel(CHANNEL).expect("open");
        hub.set_section(HubSection::Channels);
        hub.settle_open_history();
    });
    assert_eq!(
        stream
            .view
            .read_with(stream.window, |view, _| open_id(&view.hub)
                .map(str::to_owned))
            .as_deref(),
        Some(CHANNEL)
    );
    assert!(stream.shows(59));
}

/// Both **Account**s list the **Channel**; `teams-personal` has it open after a link.
fn hub_with_the_channel_of_the_second_account() -> HubController {
    let mut hub = hub_on("teams-personal", SessionHealth::Connected);
    click(&mut hub, &link(CHANNEL, "7"));
    hub.settle_open_history();
    hub
}

fn acts_on(hub: &HubController) -> [String; 3] {
    let shown = hub.open_composer_identity().expect("identity");
    [
        shown.account_provider,
        hub.account_on_open_icon(CHANNEL).expect("send").0,
        hub.open_target_account_id(CHANNEL).expect("reply").0,
    ]
}

const SECOND: [&str; 3] = [
    "Privat · Teams Personal",
    "teams-personal",
    "teams-personal",
];

#[test]
fn a_reply_goes_out_on_the_account_the_composer_names() {
    let hub = hub_with_the_channel_of_the_second_account();
    assert_eq!(acts_on(&hub), SECOND);
}

#[test]
fn a_channel_keeps_its_account_when_the_user_comes_back_by_the_rail() {
    let mut hub = hub_with_the_channel_of_the_second_account();
    hub.set_section(HubSection::Chats);
    hub.open_account_conversation(&AccountId("teams-org".into()), DIRECT)
        .expect("open");
    hub.settle_open_history();
    hub.set_section(HubSection::Channels);
    assert_eq!(open_id(&hub), Some(CHANNEL));
    assert_eq!(acts_on(&hub), SECOND);
}

#[test]
fn a_conversation_keeps_its_account_when_the_user_comes_back_by_the_rail() {
    let mut hub = hub_on("teams-personal", SessionHealth::Connected);
    hub.set_section(HubSection::Groups);
    hub.open_account_conversation(&AccountId("teams-org".into()), GROUP)
        .expect("open");
    hub.set_section(HubSection::Chats);
    assert_eq!(open_id(&hub), Some(DIRECT));
    assert_eq!(
        hub.open_target_account_id(DIRECT).expect("account").0,
        "teams-personal"
    );
}

#[test]
fn a_channel_of_the_second_account_takes_a_message_when_the_context_hides_the_first() {
    let mut hub = hub_with_the_channel_of_the_second_account();
    hub.set_context_filter(ContextFilter::Personal);
    assert_eq!(open_id(&hub), Some(CHANNEL));
    hub.send_open_text(CHANNEL, "hi").expect("send");
}

#[test]
fn a_key_steps_through_both_channels_with_the_same_id() {
    let mut hub = hub();
    hub.set_section(HubSection::Channels);
    let mut opened = Vec::new();
    for _ in 0..2 {
        assert!(hub.step_chat_selection_by_key("j", false));
        opened.push(hub.selected_conversation_account.clone().expect("open").0);
        let marked = hub.channel_list_rows();
        assert_eq!(marked.iter().filter(|row| row.selected).count(), 1);
    }
    opened.sort();
    assert_eq!(opened, ["teams-org", "teams-personal"]);
}

#[test]
fn a_history_that_lands_while_its_row_is_away_drops_the_linked_message() {
    let mut hub = hub();
    click(&mut hub, &link(GROUP, "20"));
    hub.set_section(HubSection::Chats);
    hub.settle_open_history();
    hub.set_section(HubSection::Groups);
    assert_eq!(open_id(&hub), Some(GROUP));
    // Any later load, as after a reply.
    hub.retry_open_history();
    hub.settle_open_history();
    assert_eq!(hub.linked_message_to_show(), None);
}

#[test]
fn a_linked_message_that_is_there_clears_the_word_about_one_that_was_not() {
    let mut hub = hub();
    click(&mut hub, &link(DIRECT, "999"));
    hub.settle_open_history();
    assert!(hub.shown_status_error().is_some());
    click(&mut hub, &link(DIRECT, "20"));
    assert_eq!(hub.shown_status_error(), None);
}

#[test]
fn a_key_steps_past_a_channel_whose_account_cannot_open_it() {
    let mut hub = hub();
    let channel = |id: &str, account: &str| ChannelSummary {
        id: id.into(),
        account_id: AccountId(account.into()),
        title: id.into(),
        ..hub.cached_channels[0].clone()
    };
    let rows = vec![
        channel("c1", "teams-org"),
        channel("c2", "signed-out"),
        channel("c3", "teams-org"),
    ];
    hub.cached_channels = rows;
    hub.set_section(HubSection::Channels);
    for _ in 0..3 {
        assert!(hub.step_chat_selection_by_key("j", false));
    }
    assert_eq!(open_id(&hub), Some("c3"));
}
