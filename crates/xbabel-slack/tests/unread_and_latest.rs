//! Slack unread counts and latest line from `conversations.info` and history.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::{Duration, Instant};
use xbabel_core::{AccountId, ChatProvider, ConversationSummary};
use xbabel_slack::SlackHttpChatProvider;

struct MockSlack {
    base: String,
    requests: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}

fn mock_slack(handler: impl Fn(&str) -> String + Send + 'static) -> MockSlack {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let requests = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let seen = std::sync::Arc::clone(&requests);
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut buf = [0u8; 16384];
            let read = stream.read(&mut buf).unwrap_or(0);
            let request = String::from_utf8_lossy(&buf[..read]).into_owned();
            seen.lock().expect("requests").push(request.clone());
            let payload = handler(&request);
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    MockSlack { base, requests }
}

fn provider(server: &MockSlack) -> SlackHttpChatProvider {
    SlackHttpChatProvider::new(
        AccountId("slack-1".into()),
        "xoxp-test".into(),
        server.base.clone(),
    )
}

fn last_background_list(provider: &SlackHttpChatProvider) -> Vec<ConversationSummary> {
    assert!(provider.begin_background_inbox_refresh());
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut last = None;
    loop {
        if let Some(result) = provider.take_background_inbox_refresh() {
            last = Some(result.expect("refresh"));
        }
        if !provider.background_inbox_refresh_pending()
            && let Some(listed) = last
        {
            return listed;
        }
        if Instant::now() > deadline {
            panic!("background inbox refresh did not finish");
        }
        thread::sleep(Duration::from_millis(10));
    }
}

fn users_list_empty() -> String {
    r#"{"ok":true,"members":[],"response_metadata":{"next_cursor":""}}"#.into()
}

fn auth_ok() -> String {
    r#"{"ok":true,"team":"Example","team_id":"T1","user_id":"USELF"}"#.into()
}

#[test]
fn direct_unread_comes_from_conversations_info() {
    let server = mock_slack(|request| {
        if request.contains("/auth.test") {
            auth_ok()
        } else if request.contains("/users.conversations") {
            r#"{"ok":true,"channels":[
              {"id":"D1","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UADA","unread_count_display":0}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/users.list") {
            users_list_empty()
        } else if request.contains("/conversations.info") {
            r#"{"ok":true,"channel":{"id":"D1","unread_count_display":4,"latest":{"ts":"1700000001.000100","text":"hello ada","user":"UADA"}}}"#
                .into()
        } else if request.contains("/conversations.history") {
            r#"{"ok":true,"messages":[{"ts":"1700000001.000100","text":"hello ada","user":"UADA"}]}"#
                .into()
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    });
    let provider = provider(&server);

    let listed = last_background_list(&provider);

    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].unread_count, 4);
}

#[test]
fn direct_latest_line_comes_from_conversations_info() {
    let server = mock_slack(|request| {
        if request.contains("/auth.test") {
            auth_ok()
        } else if request.contains("/users.conversations") {
            r#"{"ok":true,"channels":[
              {"id":"D1","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UADA","unread_count_display":0}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/users.list") {
            users_list_empty()
        } else if request.contains("/conversations.info") {
            r#"{"ok":true,"channel":{"id":"D1","unread_count_display":4,"latest":{"ts":"1700000001.000100","text":"hello ada","user":"UADA"}}}"#
                .into()
        } else if request.contains("/conversations.history") {
            r#"{"ok":true,"messages":[{"ts":"1700000001.000100","text":"hello ada","user":"UADA"}]}"#
                .into()
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    });
    let provider = provider(&server);

    let listed = last_background_list(&provider);

    assert_eq!(listed[0].latest_line, "hello ada");
}

#[test]
fn group_unread_counts_history_newer_than_last_read_skipping_signed_in_user() {
    let server = mock_slack(|request| {
        if request.contains("/auth.test") {
            auth_ok()
        } else if request.contains("/users.conversations") {
            r#"{"ok":true,"channels":[
              {"id":"G1","name":"ops","is_im":false,"is_mpim":false,"is_private":true}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/users.list") {
            users_list_empty()
        } else if request.contains("/conversations.info") {
            r#"{"ok":true,"channel":{"id":"G1","last_read":"1700000000.000100"}}"#.into()
        } else if request.contains("/conversations.history") {
            r#"{"ok":true,"messages":[
              {"ts":"1700000003.000100","text":"mine","user":"USELF"},
              {"ts":"1700000002.000100","text":"newer","user":"UADA"},
              {"ts":"1700000001.000100","text":"also newer","user":"UBEA"},
              {"ts":"1700000000.000100","text":"already read","user":"UADA"}
            ]}"#
            .into()
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    });
    let provider = provider(&server);

    let listed = last_background_list(&provider);

    assert_eq!(listed[0].unread_count, 2);
}

#[test]
fn group_all_zero_last_read_counts_history_up_to_ninety_nine() {
    let server = mock_slack(|request| {
        if request.contains("/auth.test") {
            auth_ok()
        } else if request.contains("/users.conversations") {
            r#"{"ok":true,"channels":[
              {"id":"G1","name":"ops","is_im":false,"is_mpim":false,"is_private":true}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/users.list") {
            users_list_empty()
        } else if request.contains("/conversations.info") {
            r#"{"ok":true,"channel":{"id":"G1","last_read":"0000000000.000000"}}"#.into()
        } else if request.contains("/conversations.history") {
            let messages: String = (1..=120)
                .rev()
                .map(|n| {
                    format!(r#"{{"ts":"1700000{n:03}.000100","text":"line {n}","user":"UADA"}}"#)
                })
                .collect::<Vec<_>>()
                .join(",");
            format!(r#"{{"ok":true,"messages":[{messages}]}}"#)
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    });
    let provider = provider(&server);

    let listed = last_background_list(&provider);

    assert_eq!(listed[0].unread_count, 99);
}

#[test]
fn group_unread_stops_at_ninety_nine() {
    let server = mock_slack(|request| {
        if request.contains("/auth.test") {
            auth_ok()
        } else if request.contains("/users.conversations") {
            r#"{"ok":true,"channels":[
              {"id":"G1","name":"ops","is_im":false,"is_mpim":false,"is_private":true}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/users.list") {
            users_list_empty()
        } else if request.contains("/conversations.info") {
            r#"{"ok":true,"channel":{"id":"G1","last_read":"1600000000.000000"}}"#.into()
        } else if request.contains("/conversations.history") {
            let messages: String = (1..=110)
                .rev()
                .map(|n| {
                    format!(r#"{{"ts":"1700000{n:03}.000100","text":"line {n}","user":"UADA"}}"#)
                })
                .collect::<Vec<_>>()
                .join(",");
            format!(r#"{{"ok":true,"messages":[{messages}]}}"#)
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    });
    let provider = provider(&server);

    let listed = last_background_list(&provider);

    assert_eq!(listed[0].unread_count, 99);
}

#[test]
fn latest_line_is_the_last_real_chat_text() {
    let server = mock_slack(|request| {
        if request.contains("/auth.test") {
            auth_ok()
        } else if request.contains("/users.conversations") {
            r#"{"ok":true,"channels":[
              {"id":"D1","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UADA"}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/users.list") {
            users_list_empty()
        } else if request.contains("/conversations.info") {
            r#"{"ok":true,"channel":{"id":"D1","unread_count_display":1,"latest":{"ts":"1700000002.000100","text":"<@UADA> has joined the channel","user":"UADA","subtype":"channel_join"}}}"#
                .into()
        } else if request.contains("/conversations.history") {
            r#"{"ok":true,"messages":[
              {"ts":"1700000002.000100","text":"<@UADA> has joined the channel","user":"UADA","subtype":"channel_join"},
              {"ts":"1700000001.000100","text":"hello ada","user":"UADA"}
            ]}"#
            .into()
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    });
    let provider = provider(&server);

    let listed = last_background_list(&provider);

    assert_eq!(listed[0].latest_line, "hello ada");
}

#[test]
fn latest_line_file_without_text_uses_the_stable_file_placeholder() {
    let server = mock_slack(|request| {
        if request.contains("/auth.test") {
            auth_ok()
        } else if request.contains("/users.conversations") {
            r#"{"ok":true,"channels":[
              {"id":"D1","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UADA"}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/users.list") {
            users_list_empty()
        } else if request.contains("/conversations.info") {
            r#"{"ok":true,"channel":{"id":"D1","unread_count_display":0,"latest":{"ts":"1700000001.000100","text":"","user":"UADA","files":[{"id":"F1","name":"notes.pdf"}]}}}"#
                .into()
        } else if request.contains("/conversations.history") {
            r#"{"ok":true,"messages":[
              {"ts":"1700000001.000100","text":"","user":"UADA","files":[{"id":"F1","name":"notes.pdf"}]}
            ]}"#
            .into()
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    });
    let provider = provider(&server);

    let listed = last_background_list(&provider);

    assert_eq!(listed[0].latest_line, xbabel_slack::SLACK_FILE_LATEST_LINE);
}

#[test]
fn latest_line_skips_join_subtype() {
    let server = mock_slack(|request| {
        if request.contains("/auth.test") {
            auth_ok()
        } else if request.contains("/users.conversations") {
            r#"{"ok":true,"channels":[
              {"id":"G1","name":"ops","is_im":false,"is_mpim":false,"is_private":true}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/users.list") {
            users_list_empty()
        } else if request.contains("/conversations.info") {
            r#"{"ok":true,"channel":{"id":"G1","last_read":"1700000000.000000"}}"#.into()
        } else if request.contains("/conversations.history") {
            r#"{"ok":true,"messages":[
              {"ts":"1700000002.000100","text":"<@UADA> has joined the channel","user":"UADA","subtype":"channel_join"},
              {"ts":"1700000001.000100","text":"standup notes","user":"UADA"}
            ]}"#
            .into()
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    });
    let provider = provider(&server);

    let listed = last_background_list(&provider);

    assert_eq!(listed[0].latest_line, "standup notes");
}

#[test]
fn latest_line_skips_leave_subtype() {
    let server = mock_slack(|request| {
        if request.contains("/auth.test") {
            auth_ok()
        } else if request.contains("/users.conversations") {
            r#"{"ok":true,"channels":[
              {"id":"G1","name":"ops","is_im":false,"is_mpim":false,"is_private":true}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/users.list") {
            users_list_empty()
        } else if request.contains("/conversations.info") {
            r#"{"ok":true,"channel":{"id":"G1","last_read":"1700000000.000000"}}"#.into()
        } else if request.contains("/conversations.history") {
            r#"{"ok":true,"messages":[
              {"ts":"1700000002.000100","text":"<@UADA> has left the channel","user":"UADA","subtype":"channel_leave"},
              {"ts":"1700000001.000100","text":"standup notes","user":"UADA"}
            ]}"#
            .into()
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    });
    let provider = provider(&server);

    let listed = last_background_list(&provider);

    assert_eq!(listed[0].latest_line, "standup notes");
}

#[test]
fn latest_line_skips_a_tombstone() {
    let server = mock_slack(|request| {
        if request.contains("/auth.test") {
            auth_ok()
        } else if request.contains("/users.conversations") {
            r#"{"ok":true,"channels":[
              {"id":"G1","name":"ops","is_im":false,"is_mpim":false,"is_private":true}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/users.list") {
            users_list_empty()
        } else if request.contains("/conversations.info") {
            r#"{"ok":true,"channel":{"id":"G1","last_read":"1700000000.000000"}}"#.into()
        } else if request.contains("/conversations.history") {
            r#"{"ok":true,"messages":[
              {"ts":"1700000002.000100","text":"This message was deleted.","user":"UADA","subtype":"tombstone"},
              {"ts":"1700000001.000100","text":"standup notes","user":"UADA"}
            ]}"#
            .into()
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    });
    let provider = provider(&server);

    let listed = last_background_list(&provider);

    assert_eq!(listed[0].latest_line, "standup notes");
}

fn info_request_count(server: &MockSlack) -> usize {
    server
        .requests
        .lock()
        .expect("requests")
        .iter()
        .filter(|request| request.contains("/conversations.info"))
        .count()
}

#[test]
fn enrichment_runs_at_most_once_a_minute_per_account() {
    let server = mock_slack(|request| {
        if request.contains("/auth.test") {
            auth_ok()
        } else if request.contains("/users.conversations") {
            r#"{"ok":true,"channels":[
              {"id":"D1","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UADA","updated":1700000001000}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/users.list") {
            users_list_empty()
        } else if request.contains("/conversations.info") {
            r#"{"ok":true,"channel":{"id":"D1","unread_count_display":4,"latest":{"ts":"1700000001.000100","text":"hello ada","user":"UADA"}}}"#
                .into()
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    });
    let provider = provider(&server);
    provider.set_now_epoch_secs(1_700_000_000);

    let _ = last_background_list(&provider);
    let after_first = info_request_count(&server);
    provider.set_now_epoch_secs(1_700_000_030);
    let listed = last_background_list(&provider);

    assert_eq!(after_first, 1);
    assert_eq!(info_request_count(&server), after_first);
    assert_eq!(listed[0].unread_count, 4);
    assert_eq!(listed[0].latest_line, "hello ada");
}

fn info_channel_order(server: &MockSlack) -> Vec<String> {
    server
        .requests
        .lock()
        .expect("requests")
        .iter()
        .filter(|request| request.contains("/conversations.info"))
        .filter_map(|request| {
            if request.contains("channel=DNEW") {
                Some("DNEW".into())
            } else if request.contains("channel=DOLD") {
                Some("DOLD".into())
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn enrichment_visits_newest_updated_conversations_first() {
    let server = mock_slack(|request| {
        if request.contains("/auth.test") {
            auth_ok()
        } else if request.contains("/users.conversations") {
            r#"{"ok":true,"channels":[
              {"id":"DOLD","name":"old","is_im":true,"is_mpim":false,"is_private":true,"user":"UOLD","updated":1600000000000},
              {"id":"DNEW","name":"new","is_im":true,"is_mpim":false,"is_private":true,"user":"UNEW","updated":1700000000000}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/users.list") {
            users_list_empty()
        } else if request.contains("/conversations.info") && request.contains("channel=DNEW") {
            r#"{"ok":true,"channel":{"id":"DNEW","unread_count_display":1,"latest":{"ts":"1700000001.000100","text":"new line","user":"UNEW"}}}"#
                .into()
        } else if request.contains("/conversations.info") {
            r#"{"ok":true,"channel":{"id":"DOLD","unread_count_display":1,"latest":{"ts":"1600000001.000100","text":"old line","user":"UOLD"}}}"#
                .into()
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    });
    let provider = provider(&server);

    let _ = last_background_list(&provider);

    assert_eq!(info_channel_order(&server), vec!["DNEW", "DOLD"]);
}

#[test]
fn leftover_conversation_keeps_previous_preview_until_a_later_minute() {
    let old_ready = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let ready = std::sync::Arc::clone(&old_ready);
    let server = mock_slack(move |request| {
        if request.contains("/auth.test") {
            auth_ok()
        } else if request.contains("/users.conversations") {
            r#"{"ok":true,"channels":[
              {"id":"DOLD","name":"old","is_im":true,"is_mpim":false,"is_private":true,"user":"UOLD","updated":1600000000000},
              {"id":"DNEW","name":"new","is_im":true,"is_mpim":false,"is_private":true,"user":"UNEW","updated":1700000000000}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/users.list") {
            users_list_empty()
        } else if request.contains("/conversations.info") && request.contains("channel=DNEW") {
            r#"{"ok":true,"channel":{"id":"DNEW","unread_count_display":1,"latest":{"ts":"1700000001.000100","text":"new line","user":"UNEW"}}}"#
                .into()
        } else if request.contains("/conversations.info") && request.contains("channel=DOLD") {
            if ready.load(std::sync::atomic::Ordering::SeqCst) {
                r#"{"ok":true,"channel":{"id":"DOLD","unread_count_display":2,"latest":{"ts":"1600000001.000100","text":"old line","user":"UOLD"}}}"#
                    .into()
            } else {
                r#"{"ok":false,"error":"ratelimited"}"#.into()
            }
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    });
    let provider = provider(&server);
    provider.set_now_epoch_secs(1_700_000_000);

    let first = last_background_list(&provider);
    let old = first.iter().find(|chat| chat.id == "DOLD").expect("old");
    assert_eq!(old.latest_line, "");
    assert_eq!(old.unread_count, 0);

    provider.set_now_epoch_secs(1_700_000_061);
    old_ready.store(true, std::sync::atomic::Ordering::SeqCst);
    let later = last_background_list(&provider);
    let old = later.iter().find(|chat| chat.id == "DOLD").expect("old");
    assert_eq!(old.latest_line, "old line");
    assert_eq!(old.unread_count, 2);
}

#[test]
fn leftover_conversation_keeps_cached_preview_when_slack_rate_limits() {
    let limited = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let flag = std::sync::Arc::clone(&limited);
    let server = mock_slack(move |request| {
        if request.contains("/auth.test") {
            auth_ok()
        } else if request.contains("/users.conversations") {
            r#"{"ok":true,"channels":[
              {"id":"DOLD","name":"old","is_im":true,"is_mpim":false,"is_private":true,"user":"UOLD","updated":1600000000000},
              {"id":"DNEW","name":"new","is_im":true,"is_mpim":false,"is_private":true,"user":"UNEW","updated":1700000000000}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/users.list") {
            users_list_empty()
        } else if request.contains("/conversations.info") && request.contains("channel=DNEW") {
            r#"{"ok":true,"channel":{"id":"DNEW","unread_count_display":1,"latest":{"ts":"1700000001.000100","text":"new line","user":"UNEW"}}}"#
                .into()
        } else if request.contains("/conversations.info") && request.contains("channel=DOLD") {
            if flag.load(std::sync::atomic::Ordering::SeqCst) {
                r#"{"ok":false,"error":"ratelimited"}"#.into()
            } else {
                r#"{"ok":true,"channel":{"id":"DOLD","unread_count_display":2,"latest":{"ts":"1600000001.000100","text":"cached line","user":"UOLD"}}}"#
                    .into()
            }
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    });
    let provider = provider(&server);
    provider.set_now_epoch_secs(1_700_000_000);
    let first = last_background_list(&provider);
    let old = first.iter().find(|chat| chat.id == "DOLD").expect("old");
    assert_eq!(old.latest_line, "cached line");

    limited.store(true, std::sync::atomic::Ordering::SeqCst);
    provider.set_now_epoch_secs(1_700_000_061);
    let second = last_background_list(&provider);
    let old = second.iter().find(|chat| chat.id == "DOLD").expect("old");
    assert_eq!(old.latest_line, "cached line");
    assert_eq!(old.unread_count, 2);
}

#[test]
fn enrichment_remainder_waits_until_the_next_minute() {
    let server = mock_slack(|request| {
        if request.contains("/auth.test") {
            auth_ok()
        } else if request.contains("/users.conversations") {
            r#"{"ok":true,"channels":[
              {"id":"DOLD","name":"old","is_im":true,"is_mpim":false,"is_private":true,"user":"UOLD","updated":1500000000000},
              {"id":"DMID","name":"mid","is_im":true,"is_mpim":false,"is_private":true,"user":"UMID","updated":1600000000000},
              {"id":"DNEW","name":"new","is_im":true,"is_mpim":false,"is_private":true,"user":"UNEW","updated":1700000000000}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/users.list") {
            users_list_empty()
        } else if request.contains("/conversations.info") && request.contains("channel=DNEW") {
            r#"{"ok":true,"channel":{"id":"DNEW","unread_count_display":1,"latest":{"ts":"1700000001.000100","text":"new line","user":"UNEW"}}}"#
                .into()
        } else if request.contains("/conversations.info") && request.contains("channel=DMID") {
            r#"{"ok":true,"channel":{"id":"DMID","unread_count_display":1,"latest":{"ts":"1600000001.000100","text":"mid line","user":"UMID"}}}"#
                .into()
        } else if request.contains("/conversations.info") && request.contains("channel=DOLD") {
            r#"{"ok":true,"channel":{"id":"DOLD","unread_count_display":2,"latest":{"ts":"1500000001.000100","text":"old line","user":"UOLD"}}}"#
                .into()
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    });
    let provider = provider(&server);
    provider.set_now_epoch_secs(1_700_000_000);

    let first = last_background_list(&provider);
    let newest = first.iter().find(|chat| chat.id == "DNEW").expect("new");
    let oldest = first.iter().find(|chat| chat.id == "DOLD").expect("old");
    assert_eq!(newest.latest_line, "new line");
    assert_eq!(oldest.latest_line, "");
    assert_eq!(oldest.unread_count, 0);

    provider.set_now_epoch_secs(1_700_000_061);
    let later = last_background_list(&provider);
    let oldest = later.iter().find(|chat| chat.id == "DOLD").expect("old");
    assert_eq!(oldest.latest_line, "old line");
    assert_eq!(oldest.unread_count, 2);
}
