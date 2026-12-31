use super::*;

fn serve_slack_inbox(delay_info: std::time::Duration) -> String {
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
            if request.contains("/conversations.info") && !delay_info.is_zero() {
                thread::sleep(delay_info);
            }
            let payload = slack_inbox_payload(&request);
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    base
}

fn slack_inbox_payload(request: &str) -> &'static str {
    if request.contains("/auth.test") {
        r#"{"ok":true,"team":"Example","team_id":"T1","user_id":"USELF"}"#
    } else if request.contains("/users.conversations") {
        r#"{"ok":true,"channels":[
          {"id":"D1","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UADA","updated":1700000001000}
        ],"response_metadata":{"next_cursor":""}}"#
    } else if request.contains("/users.list") {
        r#"{"ok":true,"members":[
          {"id":"UADA","profile":{"display_name":"Ada"}}
        ],"response_metadata":{"next_cursor":""}}"#
    } else if request.contains("/conversations.info") {
        r#"{"ok":true,"channel":{"id":"D1","unread_count_display":3,"latest":{"ts":"1700000001.000100","text":"hello ada","user":"UADA"}}}"#
    } else {
        r#"{"ok":false,"error":"unknown_method"}"#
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

#[test]
fn first_slack_refresh_shows_titles_before_unread_and_latest_line() {
    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let api_base = serve_slack_inbox(std::time::Duration::from_millis(250));
    attach_live_slack(&mut hub, &slack_account, &api_base);

    hub.refresh_live_inbox_at(12);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        hub.apply_background_inbox_refresh(12);
        let titles: Vec<_> = hub
            .chat_list_rows()
            .into_iter()
            .map(|row| row.title)
            .collect();
        if titles.iter().any(|title| title == "Ada") {
            let row = hub
                .chat_list_rows()
                .into_iter()
                .find(|row| row.title == "Ada")
                .expect("Ada");
            assert_eq!(row.preview, "");
            assert_eq!(row.unread_count, 0);
            return;
        }
        if std::time::Instant::now() > deadline {
            panic!("Slack titles did not appear before enrichment");
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

fn serve_slack_empty_and_written() -> String {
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
            let payload = if request.contains("/auth.test") {
                r#"{"ok":true,"team":"Example","team_id":"T1","user_id":"USELF"}"#
            } else if request.contains("/users.conversations") {
                r#"{"ok":true,"channels":[
                  {"id":"DEMPTY","name":"empty","is_im":true,"is_mpim":false,"is_private":true,"user":"UEMPTY","updated":1700000001000},
                  {"id":"DWRITTEN","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UADA","updated":1700000002000}
                ],"response_metadata":{"next_cursor":""}}"#
            } else if request.contains("/users.list") {
                r#"{"ok":true,"members":[
                  {"id":"UEMPTY","profile":{"display_name":"Empty"}},
                  {"id":"UADA","profile":{"display_name":"Ada"}}
                ],"response_metadata":{"next_cursor":""}}"#
            } else if request.contains("/conversations.info") && request.contains("channel=DEMPTY")
            {
                r#"{"ok":true,"channel":{"id":"DEMPTY","unread_count_display":0}}"#
            } else if request.contains("/conversations.info") {
                r#"{"ok":true,"channel":{"id":"DWRITTEN","unread_count_display":0,"latest":{"ts":"1700000002.000100","text":"hello ada","user":"UADA"}}}"#
            } else if request.contains("/conversations.history") {
                r#"{"ok":true,"messages":[]}"#
            } else {
                r#"{"ok":false,"error":"unknown_method"}"#
            };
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
fn slack_conversation_with_no_chat_line_and_unread_zero_leaves_list_and_cache() {
    use xbabel_store::InMemorySecretStore;

    let dir = tempfile::tempdir().expect("dir");
    let path = dir.path().join("hub.sqlite");
    let api_base = serve_slack_empty_and_written();
    let slack_account;
    {
        let store = SqliteHubStore::open(&path).expect("store");
        let mut hub = HubController::boot_with_secrets(
            HubConfig::default(),
            None,
            Box::new(store),
            Box::new(InMemorySecretStore::default()),
        )
        .expect("boot");
        hub.set_slack_api_base(&api_base);
        let slack_id = hub
            .add_slack_account(
                "Slack",
                "T01234567",
                "example-team",
                "U0ABCDEF",
                "xoxp-token",
                ContextKind::Work,
            )
            .expect("slack");
        slack_account = hub
            .config()
            .slack_accounts
            .iter()
            .find(|account| account.id == slack_id)
            .unwrap()
            .account_id
            .clone();
        attach_live_slack(&mut hub, &slack_account, &api_base);
        hub.refresh_live_inbox();

        let ids: Vec<_> = hub
            .chat_list_rows()
            .into_iter()
            .map(|row| row.conversation_id)
            .collect();
        assert!(!ids.iter().any(|id| id == "DEMPTY"));
        assert!(ids.iter().any(|id| id == "DWRITTEN"));
    }

    let store = SqliteHubStore::open(&path).expect("reopen");
    let hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("reboot");
    let cached: Vec<_> = hub
        .visible_conversations()
        .into_iter()
        .map(|chat| chat.id.clone())
        .collect();
    assert!(!cached.iter().any(|id| id == "DEMPTY"));
    assert!(cached.iter().any(|id| id == "DWRITTEN"));
}

const NEWEST: i64 = 1_000_000_000;
const DAY: i64 = 86_400;

fn serve_slack_activity_window() -> String {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let newest_ms = NEWEST * 1000;
    let stale_ms = (NEWEST - 184 * DAY) * 1000;
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 16384];
            let read = stream.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..read]);
            let payload = if request.contains("/auth.test") {
                r#"{"ok":true,"team":"Example","team_id":"T1","user_id":"USELF"}"#.to_string()
            } else if request.contains("/users.conversations") {
                format!(
                    r#"{{"ok":true,"channels":[
                      {{"id":"DNEW","name":"new","is_im":true,"is_mpim":false,"is_private":true,"user":"UNEW","updated":{newest_ms}}},
                      {{"id":"DSTALE","name":"stale","is_im":true,"is_mpim":false,"is_private":true,"user":"USTALE","updated":{stale_ms}}},
                      {{"id":"DNOTS","name":"nots","is_im":true,"is_mpim":false,"is_private":true,"user":"UNOTS"}}
                    ],"response_metadata":{{"next_cursor":""}}}}"#
                )
            } else if request.contains("/users.list") {
                r#"{"ok":true,"members":[
                  {"id":"UNEW","profile":{"display_name":"New"}},
                  {"id":"USTALE","profile":{"display_name":"Stale"}},
                  {"id":"UNOTS","profile":{"display_name":"NoTs"}}
                ],"response_metadata":{"next_cursor":""}}"#
                    .to_string()
            } else if request.contains("/conversations.info") && request.contains("channel=DNEW") {
                r#"{"ok":true,"channel":{"id":"DNEW","unread_count_display":0,"latest":{"ts":"1000000000.000100","text":"new line","user":"UNEW"}}}"#.to_string()
            } else if request.contains("/conversations.info") && request.contains("channel=DSTALE")
            {
                r#"{"ok":true,"channel":{"id":"DSTALE","unread_count_display":0,"latest":{"ts":"984102400.000100","text":"stale line","user":"USTALE"}}}"#.to_string()
            } else if request.contains("/conversations.info") {
                r#"{"ok":true,"channel":{"id":"DNOTS","unread_count_display":0,"latest":{"ts":"1000000000.000100","text":"no ts line","user":"UNOTS"}}}"#.to_string()
            } else {
                r#"{"ok":false,"error":"unknown_method"}"#.to_string()
            };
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
fn slack_conversation_older_than_183_days_before_newest_hub_activity_is_hidden() {
    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let api_base = serve_slack_activity_window();
    attach_live_slack(&mut hub, &slack_account, &api_base);
    hub.refresh_live_inbox();

    let provider = hub
        .chat_providers
        .iter()
        .find(|provider| provider.account_id() == &slack_account)
        .expect("slack provider");
    assert_eq!(provider.latest_message_epoch_secs("DNEW"), Some(NEWEST));
    assert_eq!(
        provider.latest_message_epoch_secs("DSTALE"),
        Some(NEWEST - 184 * DAY)
    );

    let ids: Vec<_> = hub
        .chat_list_rows()
        .into_iter()
        .map(|row| row.conversation_id)
        .collect();
    assert!(!ids.iter().any(|id| id == "DSTALE"));
    assert!(ids.iter().any(|id| id == "DNEW"));
}

#[test]
fn slack_conversation_without_activity_timestamp_stays_listed() {
    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let api_base = serve_slack_activity_window();
    attach_live_slack(&mut hub, &slack_account, &api_base);
    hub.refresh_live_inbox();

    let provider = hub
        .chat_providers
        .iter()
        .find(|provider| provider.account_id() == &slack_account)
        .expect("slack provider");
    assert_eq!(provider.latest_message_epoch_secs("DNOTS"), None);

    let ids: Vec<_> = hub
        .chat_list_rows()
        .into_iter()
        .map(|row| row.conversation_id)
        .collect();
    assert!(ids.iter().any(|id| id == "DNOTS"));
}

#[test]
fn matrix_list_refresh_does_not_start_slack_style_conversation_enrichment() {
    use xbabel_matrix::FakeMatrixChatProvider;

    let (mut hub, matrix_account) = boot_matrix_hub();
    let mut matrix = FakeMatrixChatProvider::new(matrix_account.clone());
    matrix.conversations = vec![ConversationSummary {
        id: "!dm:example.test".into(),
        account_id: matrix_account,
        context: ContextKind::Personal,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }];
    matrix.messages.insert(
        "!dm:example.test".into(),
        vec![ChatLine {
            root_id: None,
            links: Vec::new(),
            id: "m1".into(),
            body: "history line".into(),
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
    hub.attach_chat_provider(Box::new(matrix));
    hub.set_context_filter(ContextFilter::All);
    hub.refresh_live_inbox();

    let rows = hub.chat_list_rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].title, "Ada");
    assert_eq!(rows[0].preview, "");
}

fn serve_slack_file_without_text() -> String {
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
            let payload = if request.contains("/auth.test") {
                r#"{"ok":true,"team":"Example","team_id":"T1","user_id":"USELF"}"#
            } else if request.contains("/users.conversations") {
                r#"{"ok":true,"channels":[
                  {"id":"D1","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UADA","updated":1700000001000}
                ],"response_metadata":{"next_cursor":""}}"#
            } else if request.contains("/users.list") {
                r#"{"ok":true,"members":[
                  {"id":"UADA","profile":{"display_name":"Ada"}}
                ],"response_metadata":{"next_cursor":""}}"#
            } else if request.contains("/conversations.info") {
                r#"{"ok":true,"channel":{"id":"D1","unread_count_display":0,"latest":{"ts":"1700000001.000100","text":"","user":"UADA","files":[{"id":"F1"}]}}}"#
            } else {
                r#"{"ok":false,"error":"unknown_method"}"#
            };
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
fn slack_file_without_text_preview_is_datei_on_german_hub() {
    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    let api_base = serve_slack_file_without_text();
    attach_live_slack(&mut hub, &slack_account, &api_base);
    hub.refresh_live_inbox();

    let rows = hub.chat_list_rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].preview, "Datei");
}

#[test]
fn slack_file_without_text_preview_is_file_on_english_hub() {
    let (mut hub, slack_account) = boot_slack_hub(ContextKind::Work);
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("language");
    let api_base = serve_slack_file_without_text();
    attach_live_slack(&mut hub, &slack_account, &api_base);
    hub.refresh_live_inbox();

    let rows = hub.chat_list_rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].preview, "File");
}
