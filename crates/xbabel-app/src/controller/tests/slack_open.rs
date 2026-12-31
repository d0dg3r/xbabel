//! Opening a Slack Conversation: latest fifty lines, sender names, own «Du».

use super::*;
use xbabel_core::ChatLine;

fn serve_slack_open_history(history_json: String) -> String {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 16384];
            let read = stream.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..read]);
            let payload = slack_open_payload(&request, &history_json);
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    base
}

fn slack_open_payload(request: &str, history_json: &str) -> String {
    if request.contains("/auth.test") {
        r#"{"ok":true,"team":"Example","team_id":"T1","user_id":"USELF"}"#.into()
    } else if request.contains("/users.conversations") {
        r#"{"ok":true,"channels":[
          {"id":"D1","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UADA","updated":1700000001000}
        ],"response_metadata":{"next_cursor":""}}"#
            .into()
    } else if request.contains("/users.list") {
        r#"{"ok":true,"members":[
          {"id":"UADA","profile":{"display_name":"Ada"}},
          {"id":"USELF","profile":{"display_name":"Self"}}
        ],"response_metadata":{"next_cursor":""}}"#
            .into()
    } else if request.contains("/conversations.info") {
        r#"{"ok":true,"channel":{"id":"D1","unread_count_display":1,"latest":{"ts":"1700000050.000100","text":"line-50","user":"UADA"}}}"#
            .into()
    } else if request.contains("/conversations.history") {
        history_json.into()
    } else if request.contains("/conversations.mark") {
        r#"{"ok":true}"#.into()
    } else {
        r#"{"ok":false,"error":"unknown_method"}"#.into()
    }
}

fn attach_live_slack(hub: &mut HubController, account_id: &AccountId, api_base: &str) {
    hub.set_slack_api_base(api_base);
    hub.attach_blocking_chat_provider(Box::new(xbabel_slack::SlackHttpChatProvider::with_context(
        account_id.clone(),
        "xoxp-token".into(),
        api_base.to_string(),
        ContextKind::Work,
    )));
}

fn wait_for_slack_open(hub: &mut HubController) {
    use std::thread;
    use std::time::{Duration, Instant};

    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        // What the one-second tick does.
        hub.refresh_stream(12);
        hub.poll_open_history();
        hub.poll_chat_actions();
        if hub
            .open_thread()
            .is_some_and(|thread| !thread.lines.is_empty())
        {
            return;
        }
        if Instant::now() >= deadline {
            panic!("Slack open did not apply on a later tick");
        }
        thread::sleep(Duration::from_millis(10));
    }
}

fn fifty_newest_first() -> String {
    let mut messages = Vec::new();
    for n in (1..=50).rev() {
        messages.push(format!(
            r#"{{"ts":"17000000{n:02}.000100","user":"UADA","text":"line-{n}"}}"#
        ));
    }
    format!(r#"{{"ok":true,"messages":[{}]}}"#, messages.join(","))
}

#[test]
fn opening_a_slack_conversation_returns_before_history_finishes() {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;
    use std::time::{Duration, Instant};

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let api_base = format!("http://{}", listener.local_addr().expect("addr"));
    let history = fifty_newest_first();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 16384];
            let read = stream.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..read]);
            if request.contains("/conversations.history") || request.contains("/conversations.mark")
            {
                thread::sleep(Duration::from_millis(1500));
            }
            let payload = slack_open_payload(&request, &history);
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });

    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    attach_live_slack(&mut hub, &slack_account, &api_base);
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Chats);

    let started = Instant::now();
    hub.open_conversation("D1").expect("open begin");
    assert!(
        started.elapsed() < Duration::from_millis(800),
        "opening a Slack Conversation must not wait on history or mark-read"
    );
}

#[test]
fn opening_a_slack_conversation_shows_fifty_lines_oldest_first() {
    let history = fifty_newest_first();
    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let api_base = serve_slack_open_history(history);
    attach_live_slack(&mut hub, &slack_account, &api_base);
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Chats);

    hub.open_conversation("D1").expect("open");
    wait_for_slack_open(&mut hub);

    let lines = &hub.open_thread().expect("open stream").lines;
    assert_eq!(lines.len(), 50);
    assert_eq!(lines[0].body, "line-1");
    assert_eq!(lines[49].body, "line-50");
}

fn ada_history() -> String {
    r#"{"ok":true,"messages":[
      {"ts":"1700000002.000100","user":"UADA","text":"hello ada"}
    ]}"#
    .into()
}

#[test]
fn opening_a_slack_conversation_shows_the_sender_display_name() {
    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let api_base = serve_slack_open_history(ada_history());
    attach_live_slack(&mut hub, &slack_account, &api_base);
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Chats);

    hub.open_conversation("D1").expect("open");
    wait_for_slack_open(&mut hub);

    let stream = hub.prepared_stream().expect("prepared stream");
    assert_eq!(stream.messages[0].author_label, "Ada");
}

fn own_history() -> String {
    r#"{"ok":true,"messages":[
      {"ts":"1700000003.000100","user":"USELF","text":"mine"}
    ]}"#
    .into()
}

#[test]
fn opening_a_slack_conversation_marks_own_lines_as_du_on_a_german_hub() {
    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let api_base = serve_slack_open_history(own_history());
    attach_live_slack(&mut hub, &slack_account, &api_base);
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Chats);

    hub.open_conversation("D1").expect("open");
    wait_for_slack_open(&mut hub);

    let stream = hub.prepared_stream().expect("prepared stream");
    assert_eq!(stream.messages[0].author_label, "Du");
}

fn slack_hub_whose_mark_read_fails() -> (HubController, AccountId) {
    use xbabel_core::{ChatLine, ConversationKind, ConversationSummary, ProviderError};
    use xbabel_slack::FakeSlackChatProvider;

    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let mut slack = FakeSlackChatProvider::new(slack_account.clone());
    slack.conversations = vec![ConversationSummary {
        id: "D001".into(),
        account_id: slack_account.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Slack Ada".into(),
        unread_count: 2,
        latest_line: "hi".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    slack.messages.insert(
        "D001".into(),
        vec![ChatLine {
            root_id: None,
            links: Vec::new(),
            id: "1710000000.000100".into(),
            body: "hello from slack".into(),
            parts: Vec::new(),
            edited: false,
            edit_locked: false,
            own_text: None,
            delete_locked: false,
            deleted: false,
            from_self: false,
            sender_id: None,
            sender_name: Some("Ada".into()),
            sent_epoch_secs: None,
        }],
    );
    slack.mark_read_error = Some(ProviderError::new("missing_scope"));
    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(slack)));
    hub.refresh_live_inbox();
    (hub, slack_account)
}

#[test]
fn slack_mark_read_failure_still_opens_the_stream() {
    let (mut hub, _) = slack_hub_whose_mark_read_fails();

    hub.open_conversation("D001")
        .expect("open despite mark-read failure");
    wait_for_slack_open(&mut hub);

    assert_eq!(
        hub.open_thread().expect("stream").lines[0].body,
        "hello from slack"
    );
}

#[test]
fn slack_mark_read_failure_leaves_unread_unchanged() {
    let (mut hub, _) = slack_hub_whose_mark_read_fails();

    let _ = hub.open_conversation("D001");
    wait_for_slack_open(&mut hub);

    assert_eq!(
        hub.visible_conversations()
            .iter()
            .find(|chat| chat.id == "D001")
            .expect("row")
            .unread_count,
        2
    );
}

#[test]
fn slack_mark_read_failure_shows_the_slack_sentence() {
    let (mut hub, _) = slack_hub_whose_mark_read_fails();

    let _ = hub.open_conversation("D001");
    wait_for_slack_open(&mut hub);

    let shown = hub.shown_status_error().expect("status");
    assert_eq!(
        shown,
        "Slack fehlen Berechtigungen. Ergänze die Benutzerrechte und melde dich neu an."
    );
    assert!(!shown.contains("missing_scope"));
}

struct TeamsMarkReadFails {
    account_id: AccountId,
}

impl ChatProvider for TeamsMarkReadFails {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        SessionHealth::Connected
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(vec![ConversationSummary {
            id: "19:ada_me@unq.gbl.spaces".into(),
            account_id: self.account_id.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada Lovelace".into(),
            unread_count: 2,
            latest_line: "Ship the hub".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }])
    }

    fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(vec![ChatLine {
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
        }])
    }

    fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }

    fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
        Err(ProviderError::new("teams mark failed"))
    }
}

#[test]
fn teams_mark_read_failure_opens_the_stream_and_shows_nothing() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(super::instant_pair::InstantPair::new(
        TeamsMarkReadFails {
            account_id: AccountId("teams-org".into()),
        },
    )));
    hub.refresh_live_inbox();

    hub.open_conversation("19:ada_me@unq.gbl.spaces")
        .expect("open does not wait for the mark read");
    hub.settle_open_history();

    assert_eq!(
        (
            hub.open_thread().map(|thread| thread.lines.len()),
            hub.chat_error(),
            hub.visible_conversations()
                .first()
                .map(|row| row.unread_count)
        ),
        // Teams clears the count with the open; the failed mark read does not bring it back.
        (Some(1), None, Some(0))
    );
}

fn file_history() -> String {
    r#"{"ok":true,"messages":[
      {"ts":"1700000004.000100","user":"UADA","text":"","files":[{"id":"F1","name":"notes.pdf"}]}
    ]}"#
    .into()
}

#[test]
fn opening_a_slack_conversation_shows_datei_for_a_file_without_text() {
    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let api_base = serve_slack_open_history(file_history());
    attach_live_slack(&mut hub, &slack_account, &api_base);
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Chats);

    hub.open_conversation("D1").expect("open");
    wait_for_slack_open(&mut hub);

    let stream = hub.prepared_stream().expect("prepared stream");
    assert_eq!(stream.messages[0].body, "Datei");
}
