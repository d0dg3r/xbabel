//! Open Slack Conversation: minute refresh of the latest fifty lines.

use super::*;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

fn serve_slack_changing_history(history: Arc<Mutex<String>>) -> String {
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
            let payload = slack_minute_payload(&request, &history);
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    base
}

fn slack_minute_payload(request: &str, history: &Arc<Mutex<String>>) -> String {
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
        r#"{"ok":true,"channel":{"id":"D1","unread_count_display":0,"latest":{"ts":"1700000002.000100","text":"hello ada","user":"UADA"}}}"#
            .into()
    } else if request.contains("/conversations.history") {
        history.lock().expect("history").clone()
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

fn history_hello() -> String {
    r#"{"ok":true,"messages":[
      {"ts":"1700000002.000100","user":"UADA","text":"hello ada"}
    ]}"#
    .into()
}

fn history_hello_and_ping() -> String {
    r#"{"ok":true,"messages":[
      {"ts":"1700000003.000100","user":"UADA","text":"new ping"},
      {"ts":"1700000002.000100","user":"UADA","text":"hello ada"}
    ]}"#
    .into()
}

fn open_slack_hub_with_history(history: Arc<Mutex<String>>) -> HubController {
    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let api_base = serve_slack_changing_history(history);
    attach_live_slack(&mut hub, &slack_account, &api_base);
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Chats);
    hub.open_conversation("D1").expect("open");
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        hub.refresh_stream(12);
        if hub
            .open_thread()
            .is_some_and(|thread| !thread.lines.is_empty())
        {
            break;
        }
        if Instant::now() > deadline {
            panic!("Slack open did not apply on a later tick");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    hub
}

fn open_bodies(hub: &HubController) -> Vec<String> {
    hub.open_thread()
        .expect("open stream")
        .lines
        .iter()
        .map(|line| line.body.clone())
        .collect()
}

fn tick_one_minute(hub: &mut HubController) {
    for _ in 0..60 {
        hub.refresh_stream(12);
    }
}

#[test]
fn a_later_minute_applies_new_mock_lines_to_the_open_slack_stream() {
    let history = Arc::new(Mutex::new(history_hello()));
    let mut hub = open_slack_hub_with_history(Arc::clone(&history));
    assert_eq!(open_bodies(&hub), vec!["hello ada".to_string()]);

    *history.lock().expect("history") = history_hello_and_ping();
    tick_one_minute(&mut hub);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        hub.refresh_stream(12);
        if open_bodies(&hub).iter().any(|body| body == "new ping") {
            return;
        }
        if std::time::Instant::now() > deadline {
            panic!("open Slack stream did not pick up the new mock line after a minute");
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

struct DelayedHistory {
    history: Mutex<String>,
    delay: AtomicBool,
    history_requests: AtomicUsize,
}

fn serve_slack_delayed_history(state: Arc<DelayedHistory>) -> String {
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
            if request.contains("/conversations.history") {
                state.history_requests.fetch_add(1, Ordering::SeqCst);
                if state.delay.load(Ordering::SeqCst) {
                    thread::sleep(Duration::from_millis(150));
                }
            }
            let history = Arc::new(Mutex::new(state.history.lock().expect("history").clone()));
            let payload = slack_minute_payload(&request, &history);
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    base
}

#[test]
fn the_one_second_tick_does_not_call_slack_history_on_the_caller() {
    let state = Arc::new(DelayedHistory {
        history: Mutex::new(history_hello()),
        delay: AtomicBool::new(false),
        history_requests: AtomicUsize::new(0),
    });
    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let api_base = serve_slack_delayed_history(Arc::clone(&state));
    attach_live_slack(&mut hub, &slack_account, &api_base);
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Chats);
    hub.open_conversation("D1").expect("open");
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        hub.refresh_stream(12);
        if hub
            .open_thread()
            .is_some_and(|thread| !thread.lines.is_empty())
        {
            break;
        }
        if Instant::now() > deadline {
            panic!("Slack open did not apply on a later tick");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let after_open = state.history_requests.load(Ordering::SeqCst);
    state.delay.store(true, Ordering::SeqCst);

    tick_one_minute(&mut hub);
    let started = Instant::now();
    hub.refresh_stream(12);
    assert!(
        started.elapsed() < Duration::from_millis(100),
        "the one-second tick must not wait on Slack history"
    );

    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if state.history_requests.load(Ordering::SeqCst) > after_open {
            return;
        }
        if Instant::now() > deadline {
            panic!("background latest-page refresh did not ask Slack history");
        }
        hub.refresh_stream(12);
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn an_open_slack_conversation_does_not_offer_load_older_messages() {
    use xbabel_core::{ChatLine, ConversationKind, ConversationSummary};
    use xbabel_slack::FakeSlackChatProvider;

    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let mut slack = FakeSlackChatProvider::new(slack_account.clone());
    slack.conversations = vec![ConversationSummary {
        id: "D001".into(),
        account_id: slack_account,
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Slack Ada".into(),
        unread_count: 0,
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
            sender_name: None,
            sent_epoch_secs: None,
        }],
    );
    hub.attach_chat_provider(Box::new(slack));
    hub.refresh_live_inbox();
    hub.open_conversation("D001").expect("open");
    hub.refresh_stream(12);

    assert_eq!(hub.older_messages_label(), None);
}

struct TeamsOpenChat {
    account_id: AccountId,
}

impl ChatProvider for TeamsOpenChat {
    fn message_action_support(&self) -> xbabel_core::MessageActionSupport {
        xbabel_core::MessageActionSupport::ALL
    }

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
            unread_count: 0,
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
        Ok(())
    }
}

#[test]
fn an_open_teams_conversation_still_offers_load_older_messages() {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(TeamsOpenChat {
        account_id: AccountId("teams-org".into()),
    }));
    hub.refresh_live_inbox();
    hub.open_conversation("19:ada_me@unq.gbl.spaces")
        .expect("open");

    assert_eq!(hub.older_messages_label(), Some("Ältere Nachrichten laden"));
}
