//! Message actions on a Slack **Conversation**, through the blocking-**Provider** worker
//! (slack-message-actions).

use super::slack_ticks::{settle, tick_until};
use super::*;
use crate::controller::MessageActionKind;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const MESSAGE: &str = "1700000002.000100";
/// The signed-in user's own message, sent after Ada's.
const OWN: &str = "1700000003.000100";

/// What the mock Slack Web API has been asked, and whether `reactions.add` went through.
#[derive(Default)]
struct Slack {
    requests: Vec<String>,
    reacted: bool,
    /// Reactions the message already carries, as Slack's JSON array.
    seeded: &'static str,
    /// The text of an own message as Slack sends it, still escaped.
    own: Option<String>,
    /// The `subtype` of that message.
    own_subtype: Option<&'static str>,
    /// `chat.update` went through: the own message now carries the edited mark.
    updated: bool,
    /// The error `chat.update` answers instead of storing the text.
    update_refusal: Option<&'static str>,
    /// The error `chat.delete` answers instead of removing the own message.
    delete_refusal: Option<&'static str>,
    /// `conversations.history` fails once `chat.delete` went through.
    history_refused_after_delete: bool,
    /// The form bodies of `chat.update`, `chat.delete` and `chat.postMessage`, as sent.
    written: Vec<String>,
}

/// A mock Slack Web API: one direct **Conversation** with one message from Ada.
/// `reactions.add` answers `reaction_answer` after `reaction_delay`.
fn mock_slack(
    reaction_answer: &'static str,
    reaction_delay: Duration,
) -> (String, Arc<Mutex<Slack>>) {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let slack = Arc::new(Mutex::new(Slack::default()));
    let seen = Arc::clone(&slack);
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let seen = Arc::clone(&seen);
            thread::spawn(move || {
                let mut buf = [0u8; 16384];
                let read = stream.read(&mut buf).unwrap_or(0);
                let request = String::from_utf8_lossy(&buf[..read]).into_owned();
                let path = request.split_whitespace().nth(1).unwrap_or("").to_string();
                seen.lock().expect("slack").requests.push(path.clone());
                let payload = if path.contains("/reactions.add") {
                    thread::sleep(reaction_delay);
                    if reaction_answer.contains(r#""ok":true"#) {
                        seen.lock().expect("slack").reacted = true;
                    }
                    reaction_answer.to_string()
                } else if path.contains("/chat.update") {
                    update(&mut seen.lock().expect("slack"), &request)
                } else if path.contains("/chat.delete") {
                    delete(&mut seen.lock().expect("slack"), &request)
                } else if path.contains("/chat.postMessage") {
                    let mut slack = seen.lock().expect("slack");
                    slack.written.push(form_body(&request));
                    r#"{"ok":true}"#.to_string()
                } else if path.contains("/conversations.history") {
                    history(&seen.lock().expect("slack"))
                } else {
                    payload(&path).to_string()
                };
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                    payload.len()
                );
                let _ = stream.write_all(resp.as_bytes());
            });
        }
    });
    (base, slack)
}

fn form_body(request: &str) -> String {
    request.split("\r\n\r\n").nth(1).unwrap_or("").to_string()
}

/// One `application/x-www-form-urlencoded` value.
fn form_decode(value: &str) -> String {
    let mut pieces = value.split('%');
    let mut bytes = pieces.next().unwrap_or("").replace('+', " ").into_bytes();
    for piece in pieces {
        bytes.push(u8::from_str_radix(&piece[..2], 16).expect("escape"));
        bytes.extend(piece[2..].replace('+', " ").into_bytes());
    }
    String::from_utf8(bytes).expect("utf-8")
}

fn update(slack: &mut Slack, request: &str) -> String {
    let body = form_body(request);
    let text = body
        .split('&')
        .find_map(|field| field.strip_prefix("text="))
        .map(form_decode);
    slack.written.push(body);
    if let Some(error) = slack.update_refusal {
        return format!(r#"{{"ok":false,"error":"{error}"}}"#);
    }
    slack.own = text;
    slack.updated = true;
    r#"{"ok":true}"#.to_string()
}

fn delete(slack: &mut Slack, request: &str) -> String {
    slack.written.push(form_body(request));
    if let Some(error) = slack.delete_refusal {
        return format!(r#"{{"ok":false,"error":"{error}"}}"#);
    }
    slack.own = None;
    r#"{"ok":true}"#.to_string()
}

fn history(slack: &Slack) -> String {
    if slack.history_refused_after_delete && slack.own.is_none() {
        return r#"{"ok":false,"error":"ratelimited"}"#.to_string();
    }
    let reactions = if slack.reacted {
        r#","reactions":[{"name":"+1","users":["USELF"],"count":1}]"#.to_string()
    } else if !slack.seeded.is_empty() {
        format!(r#","reactions":{}"#, slack.seeded)
    } else {
        String::new()
    };
    let own = slack.own.as_ref().map_or_else(String::new, |text| {
        let text = serde_json::to_string(text).expect("json");
        let edited = if slack.updated {
            r#","edited":{"user":"USELF","ts":"1700000004.000100"}"#
        } else {
            ""
        };
        let subtype = slack
            .own_subtype
            .map_or_else(String::new, |kind| format!(r#","subtype":"{kind}""#));
        format!(r#"{{"ts":"{OWN}","user":"USELF","text":{text}{edited}{subtype}}},"#)
    });
    format!(
        r#"{{"ok":true,"messages":[{own}{{"ts":"{MESSAGE}","user":"UADA","text":"hi"{reactions}}}]}}"#
    )
}

fn payload(path: &str) -> &'static str {
    if path.contains("/auth.test") {
        r#"{"ok":true,"team":"Example","team_id":"T1","user_id":"USELF"}"#
    } else if path.contains("/users.conversations") {
        r#"{"ok":true,"channels":[{"id":"D1","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UADA","updated":1700000001000},{"id":"D2","name":"bob","is_im":true,"is_mpim":false,"is_private":true,"user":"UBOB","updated":1700000000000}],"response_metadata":{"next_cursor":""}}"#
    } else if path.contains("/users.list") {
        r#"{"ok":true,"members":[{"id":"UADA","profile":{"display_name":"Ada"}}],"response_metadata":{"next_cursor":""}}"#
    } else if path.contains("/conversations.info") {
        r#"{"ok":true,"channel":{"id":"D1","unread_count_display":0}}"#
    } else if path.contains("/conversations.mark") {
        r#"{"ok":true}"#
    } else {
        r#"{"ok":false,"error":"unknown_method"}"#
    }
}

/// A **Hub** with the Slack **Conversation** open on its one message.
fn open_slack(api_base: &str) -> HubController {
    let (mut hub, account_id) = boot_slack_hub(ContextKind::Work);
    hub.set_slack_api_base(api_base);
    hub.attach_blocking_chat_provider(Box::new(xbabel_slack::SlackHttpChatProvider::with_context(
        account_id,
        "xoxp-token".into(),
        api_base.to_string(),
        ContextKind::Work,
    )));
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Chats);
    tick_until(&mut hub, "list", |hub| {
        !hub.visible_conversations().is_empty()
    });
    hub.open_conversation("D1").expect("open");
    tick_until(&mut hub, "history", |hub| {
        hub.open_thread().is_some_and(|open| !open.lines.is_empty())
    });
    hub
}

#[test]
fn a_selected_slack_message_offers_the_copy_and_exactly_the_three_reactions() {
    let (base, _) = mock_slack(r#"{"ok":true}"#, Duration::ZERO);
    let mut hub = open_slack(&base);

    hub.select_open_message(MESSAGE);

    let offered: Vec<_> = hub
        .open_message_actions(MESSAGE)
        .into_iter()
        .map(|action| (action.kind, action.label))
        .collect();
    assert_eq!(
        offered,
        [
            (MessageActionKind::Copy, "Text kopieren".to_string()),
            (MessageActionKind::React("like"), "👍".to_string()),
            (MessageActionKind::React("heart"), "❤️".to_string()),
            (MessageActionKind::React("laugh"), "😂".to_string()),
        ]
    );
}

fn reaction_keys(hub: &HubController) -> Vec<String> {
    hub.open_thread()
        .into_iter()
        .flat_map(|open| &open.lines)
        .flat_map(|line| &line.parts)
        .filter_map(|part| match part {
            xbabel_core::MessagePart::Reaction { key, .. } => Some(key.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_set_reaction_appears_after_the_background_refresh_and_the_click_does_not_wait() {
    let (base, _) = mock_slack(r#"{"ok":true}"#, Duration::from_millis(1500));
    let mut hub = open_slack(&base);

    let clicked_at = Instant::now();
    hub.run_open_message_action(MESSAGE, MessageActionKind::React("like"))
        .expect("react");

    assert!(clicked_at.elapsed() < Duration::from_millis(700));
    assert!(reaction_keys(&hub).is_empty());
    tick_until(&mut hub, "reaction", |hub| reaction_keys(hub) == ["👍"]);
}

#[test]
fn a_missing_reaction_scope_shows_the_slack_sentence_and_sending_still_works() {
    let (base, slack) = mock_slack(r#"{"ok":false,"error":"missing_scope"}"#, Duration::ZERO);
    let mut hub = open_slack(&base);

    hub.run_open_message_action(MESSAGE, MessageActionKind::React("like"))
        .expect("react starts");
    tick_until(&mut hub, "refusal", |hub| hub.chat_error().is_some());

    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some("Slack fehlen Berechtigungen. Ergänze die Benutzerrechte und melde dich neu an.")
    );
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("language");
    assert_eq!(
        hub.shown_status_error().as_deref(),
        Some("Slack is missing permissions. Add the user scopes and sign in again.")
    );
    let bodies: Vec<_> = hub
        .open_thread()
        .expect("open")
        .lines
        .iter()
        .map(|line| line.body.as_str())
        .collect();
    assert_eq!(bodies, ["hi"]);

    hub.send_conversation_text("D1", "pong").expect("send");
    tick_until(&mut hub, "post", |_| {
        let slack = slack.lock().expect("slack");
        slack
            .requests
            .iter()
            .any(|path| path.contains("/chat.postMessage"))
    });
    let sent = hub.open_thread().expect("open").lines.last().expect("line");
    assert_eq!(sent.body, "pong");
    assert!(!hub.pending_message_offers_retry(&sent.id));
}

const CHAT_THREAD: &str = include_str!("../../ui_calendar/chat_thread.rs");

#[test]
fn the_stream_shows_a_known_emoji_as_its_glyph_and_a_custom_one_by_name() {
    let (base, slack) = mock_slack(r#"{"ok":true}"#, Duration::ZERO);
    slack.lock().expect("slack").seeded = r#"[{"name":"tada","users":["UADA"],"count":1},{"name":"party-parrot","users":["UADA"],"count":1}]"#;
    let hub = open_slack(&base);

    let shown: Vec<String> = reaction_keys(&hub)
        .iter()
        .map(|key| crate::controller::format_reaction_emoji(key))
        .collect();

    assert_eq!(shown, ["🎉", ":party-parrot:"]);
    let stream: String = CHAT_THREAD.split_whitespace().collect();
    assert!(stream.contains("letemoji=format_reaction_emoji(key);"));
}

/// A **Hub** on a Slack **Conversation** that also holds an own message with this raw text.
fn open_slack_with_own(raw: &str) -> (HubController, Arc<Mutex<Slack>>) {
    let (base, slack) = mock_slack(r#"{"ok":true}"#, Duration::ZERO);
    slack.lock().expect("slack").own = Some(raw.to_string());
    (open_slack(&base), slack)
}

fn offered(hub: &HubController, message_id: &str) -> Vec<MessageActionKind> {
    hub.open_message_actions(message_id)
        .into_iter()
        .map(|action| action.kind)
        .collect()
}

/// What every message with text offers on Slack.
const ON_EVERY: [MessageActionKind; 4] = [
    MessageActionKind::Copy,
    MessageActionKind::React("like"),
    MessageActionKind::React("heart"),
    MessageActionKind::React("laugh"),
];

#[test]
fn an_own_slack_message_offers_edit_and_delete_and_a_message_of_someone_else_neither() {
    let (hub, _) = open_slack_with_own("hello");

    let mut own = vec![MessageActionKind::Edit, MessageActionKind::Delete];
    own.extend(ON_EVERY);
    assert_eq!(offered(&hub, OWN), own);
    assert_eq!(offered(&hub, MESSAGE), ON_EVERY);
    assert_eq!(hub.open_message_actions(OWN)[0].label, "Bearbeiten");
}

#[test]
fn an_own_slack_message_with_a_mention_offers_no_edit_and_keeps_its_reactions() {
    let (hub, _) = open_slack_with_own("ask <@UADA> please");

    let mut left = vec![MessageActionKind::Delete];
    left.extend(ON_EVERY);
    assert_eq!(offered(&hub, OWN), left);
}

#[test]
fn an_own_slack_message_with_a_labelled_link_offers_no_edit_and_keeps_its_reactions() {
    let (hub, _) = open_slack_with_own("read <https://docs.example.com/a|the notes>");

    let mut left = vec![MessageActionKind::Delete];
    left.extend(ON_EVERY);
    assert_eq!(offered(&hub, OWN), left);
}

#[test]
fn an_own_slack_system_notice_offers_neither_edit_nor_delete() {
    let (base, slack) = mock_slack(r#"{"ok":true}"#, Duration::ZERO);
    {
        let mut slack = slack.lock().expect("slack");
        slack.own = Some("<@USELF> has joined the channel".to_string());
        slack.own_subtype = Some("channel_join");
    }
    let hub = open_slack(&base);

    assert_eq!(offered(&hub, OWN), ON_EVERY);
}

/// The body and edited mark of the own message in the open stream.
fn own_line(hub: &HubController) -> (String, bool) {
    let line = hub
        .open_thread()
        .into_iter()
        .flat_map(|open| &open.lines)
        .find(|line| line.id == OWN)
        .expect("own line");
    (line.body.clone(), line.edited)
}

fn start_edit(hub: &mut HubController) -> String {
    hub.run_open_message_action(OWN, MessageActionKind::Edit)
        .expect("edit")
        .expect("composer text")
}

#[test]
fn a_saved_slack_edit_shows_after_the_background_refresh_with_the_edited_mark() {
    let (mut hub, _) = open_slack_with_own("a &amp; b");
    assert_eq!(start_edit(&mut hub), "a & b");

    hub.submit_open_composer("D1", "a < c").expect("save");

    tick_until(&mut hub, "edit", |hub| {
        own_line(hub) == ("a < c".to_string(), true)
    });
    assert_eq!(hub.take_saved_edit().as_deref(), Some("a < c"));
    assert_eq!(hub.open_composer_bar(), None);
}

#[test]
fn cancelling_a_slack_edit_sends_nothing() {
    let (mut hub, slack) = open_slack_with_own("hello");
    start_edit(&mut hub);

    hub.cancel_composer_mode();

    assert_eq!(hub.open_composer_bar(), None);
    settle(&mut hub);
    assert!(slack.lock().expect("slack").written.is_empty());
    assert_eq!(own_line(&hub), ("hello".to_string(), false));
}

/// The status line reads `german`, then `english` for an English **Hub**.
fn assert_shown_in_both(hub: &mut HubController, german: &str, english: &str) {
    assert_eq!(hub.shown_status_error().as_deref(), Some(german));
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("language");
    assert_eq!(hub.shown_status_error().as_deref(), Some(english));
}

#[test]
fn a_failed_slack_edit_keeps_the_line_and_the_typed_text_and_shows_the_error() {
    let (mut hub, slack) = open_slack_with_own("hello");
    slack.lock().expect("slack").update_refusal = Some("edit_window_closed");
    start_edit(&mut hub);

    hub.submit_open_composer("D1", "hello there").expect("save");
    tick_until(&mut hub, "refusal", |hub| hub.chat_error().is_some());

    assert_shown_in_both(
        &mut hub,
        "Slack erlaubt das Bearbeiten dieser Nachricht nicht mehr.",
        "Slack no longer allows editing this message.",
    );
    assert_eq!(own_line(&hub), ("hello".to_string(), false));
    // The composer is cleared only for a saved edit, and it stays the edit it was.
    assert_eq!(hub.take_saved_edit(), None);
    assert!(hub.open_composer_bar().is_some());
}

#[test]
fn a_sent_slack_line_reads_as_typed_while_the_wire_carries_it_escaped() {
    let (mut hub, slack) = open_slack_with_own("hello");

    hub.send_conversation_text("D1", "<!channel> & you")
        .expect("send");

    let sent = hub.open_thread().expect("open").lines.last().expect("line");
    assert_eq!(sent.body, "<!channel> & you");
    tick_until(&mut hub, "post", |_| {
        !slack.lock().expect("slack").written.is_empty()
    });
    assert_eq!(
        slack.lock().expect("slack").written,
        ["channel=D1&text=%26lt%3B%21channel%26gt%3B+%26amp%3B+you"]
    );
}

fn delete_label(hub: &HubController, message_id: &str) -> String {
    hub.open_message_actions(message_id)
        .into_iter()
        .find(|action| action.kind == MessageActionKind::Delete)
        .expect("delete offered")
        .label
}

fn click_delete(hub: &mut HubController) {
    hub.run_open_message_action(OWN, MessageActionKind::Delete)
        .expect("delete click");
}

#[test]
fn the_first_delete_click_on_slack_sends_nothing_and_asks() {
    for (language, before, asking) in [
        (InterfaceLanguage::German, "Löschen", "Wirklich löschen?"),
        (InterfaceLanguage::English, "Delete", "Really delete?"),
    ] {
        let (mut hub, slack) = open_slack_with_own("hello");
        hub.set_interface_language(language).expect("language");
        hub.select_open_message(OWN);
        assert_eq!(delete_label(&hub, OWN), before);

        click_delete(&mut hub);
        settle(&mut hub);

        assert_eq!(delete_label(&hub, OWN), asking);
        assert_eq!(hub.selected_open_message(), Some(OWN));
        assert!(slack.lock().expect("slack").written.is_empty());
    }
}

fn shown_ids(hub: &HubController) -> Vec<String> {
    hub.open_thread()
        .into_iter()
        .flat_map(|open| &open.lines)
        .map(|line| line.id.clone())
        .collect()
}

#[test]
fn the_second_delete_click_deletes_on_slack_and_the_line_leaves_without_undo() {
    let (mut hub, slack) = open_slack_with_own("hello");
    hub.select_open_message(OWN);

    click_delete(&mut hub);
    click_delete(&mut hub);

    tick_until(&mut hub, "delete", |hub| shown_ids(hub) == [MESSAGE]);
    assert_eq!(
        slack.lock().expect("slack").written,
        ["channel=D1&ts=1700000003.000100"]
    );
    assert_eq!(hub.open_undo_delete_bar(), None);
}

#[test]
fn a_deleted_slack_line_leaves_the_stream_even_when_the_refresh_fails() {
    let (mut hub, slack) = open_slack_with_own("hello");
    slack.lock().expect("slack").history_refused_after_delete = true;

    click_delete(&mut hub);
    click_delete(&mut hub);

    tick_until(&mut hub, "delete", |hub| shown_ids(hub) == [MESSAGE]);
    hub.open_conversation("D1").expect("reopen");
    assert_eq!(shown_ids(&hub), [MESSAGE]);
}

#[test]
fn a_failed_slack_delete_keeps_the_line_and_shows_the_error() {
    let (mut hub, slack) = open_slack_with_own("hello");
    slack.lock().expect("slack").delete_refusal = Some("cant_delete_message");

    click_delete(&mut hub);
    click_delete(&mut hub);
    tick_until(&mut hub, "refusal", |hub| hub.chat_error().is_some());

    assert_shown_in_both(
        &mut hub,
        "Slack lässt dich diese Nachricht nicht löschen.",
        "Slack does not let you delete this message.",
    );
    assert_eq!(own_line(&hub), ("hello".to_string(), false));
    assert_eq!(hub.open_undo_delete_bar(), None);
}

#[test]
fn a_load_that_started_before_a_delete_does_not_bring_the_line_back() {
    let (mut hub, slack) = open_slack_with_own("hello");
    settle(&mut hub);
    slack.lock().expect("slack").history_refused_after_delete = true;
    let loads = |slack: &Mutex<Slack>| {
        let slack = slack.lock().expect("slack");
        slack
            .requests
            .iter()
            .filter(|path| path.contains("/conversations.history"))
            .count()
    };
    let before = loads(&slack);
    // This load reads the message, and lands after the delete.
    hub.retry_open_history();
    let deadline = Instant::now() + Duration::from_secs(8);
    while loads(&slack) == before {
        assert!(Instant::now() < deadline, "load");
        std::thread::sleep(Duration::from_millis(5));
    }

    click_delete(&mut hub);
    click_delete(&mut hub);
    while shown_ids(&hub) != [MESSAGE] {
        assert!(Instant::now() < deadline, "delete");
        hub.poll_chat_actions();
        std::thread::sleep(Duration::from_millis(5));
    }
    settle(&mut hub);

    assert_eq!(shown_ids(&hub), [MESSAGE]);
}

/// The own message asks «Wirklich löschen?» after a first click.
fn ask_to_delete() -> (HubController, Arc<Mutex<Slack>>) {
    let (mut hub, slack) = open_slack_with_own("hello");
    hub.select_open_message(OWN);
    click_delete(&mut hub);
    assert_eq!(delete_label(&hub, OWN), "Wirklich löschen?");
    (hub, slack)
}

/// The question is gone, and one more «Löschen» only asks again.
fn assert_question_reset(hub: &mut HubController, slack: &Mutex<Slack>) {
    assert_eq!(delete_label(hub, OWN), "Löschen");
    click_delete(hub);
    settle(hub);
    assert!(slack.lock().expect("slack").written.is_empty());
}

#[test]
fn selecting_another_slack_message_resets_the_delete_question() {
    let (mut hub, slack) = ask_to_delete();

    hub.select_open_message(MESSAGE);
    hub.select_open_message(OWN);

    assert_question_reset(&mut hub, &slack);
}

#[test]
fn clearing_the_selection_resets_the_delete_question() {
    let (mut hub, slack) = ask_to_delete();

    hub.select_open_message(OWN);
    assert_eq!(hub.selected_open_message(), None);
    hub.select_open_message(OWN);

    assert_question_reset(&mut hub, &slack);
}

#[test]
fn leaving_the_conversation_resets_the_delete_question() {
    let (mut hub, slack) = ask_to_delete();

    hub.open_conversation("D2").expect("other");
    hub.open_conversation("D1").expect("back");
    tick_until(&mut hub, "history", |hub| shown_ids(hub).len() == 2);

    assert_question_reset(&mut hub, &slack);
}

#[test]
fn leaving_the_chats_section_resets_the_delete_question() {
    let (mut hub, slack) = ask_to_delete();

    hub.set_section(HubSection::Calendar);
    hub.set_section(HubSection::Chats);

    assert_question_reset(&mut hub, &slack);
}

#[test]
fn starting_an_edit_resets_the_delete_question() {
    let (mut hub, slack) = ask_to_delete();

    start_edit(&mut hub);
    hub.cancel_composer_mode();

    assert_question_reset(&mut hub, &slack);
}

#[test]
fn a_refresh_without_the_message_resets_the_delete_question() {
    let (mut hub, slack) = ask_to_delete();

    // Gone on Slack, then listed again: the refreshes of the open stream bring both.
    slack.lock().expect("slack").own = None;
    tick_until(&mut hub, "gone", |hub| shown_ids(hub) == [MESSAGE]);
    slack.lock().expect("slack").own = Some("hello".to_string());
    tick_until(&mut hub, "back", |hub| shown_ids(hub).len() == 2);

    assert_eq!(delete_label(&hub, OWN), "Löschen");
}
