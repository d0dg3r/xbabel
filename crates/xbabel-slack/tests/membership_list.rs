//! Slack membership list: `users.conversations` and `users.list` paging.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;
use xbabel_core::{AccountId, ChatProvider};
use xbabel_slack::SlackHttpChatProvider;

struct MockSlack {
    base: String,
    requests: Arc<Mutex<Vec<String>>>,
}

fn mock_slack(handler: impl Fn(&str) -> String + Send + 'static) -> MockSlack {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let requests = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&requests);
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

#[test]
fn list_pages_users_conversations_until_slack_returns_no_further_page() {
    let server = mock_slack(|request| {
        if request.contains("/users.conversations") && request.contains("cursor=page-2") {
            r#"{"ok":true,"channels":[
              {"id":"G2","name":"ops","is_im":false,"is_mpim":false,"is_private":true}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/users.conversations") {
            r#"{"ok":true,"channels":[
              {"id":"D1","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UADA"}
            ],"response_metadata":{"next_cursor":"page-2"}}"#
                .into()
        } else if request.contains("/users.list") {
            r#"{"ok":true,"members":[],"response_metadata":{"next_cursor":""}}"#.into()
        } else if request.contains("/conversations.list") {
            r#"{"ok":true,"channels":[
              {"id":"D1","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UADA"}
            ]}"#
            .into()
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    });
    let provider = provider(&server);

    let listed = provider.list_conversations().expect("list");
    let ids: Vec<_> = listed.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, vec!["D1", "G2"]);

    let requests = server.requests.lock().expect("requests").clone();
    assert!(
        requests.iter().any(|r| {
            r.contains("/users.conversations")
                && (r.contains("im,mpim,private_channel")
                    || r.contains("im%2Cmpim%2Cprivate_channel"))
        }),
        "membership list must use users.conversations with im,mpim,private_channel"
    );
    assert!(
        requests.iter().any(|r| r.contains("cursor=page-2")),
        "membership list must follow next_cursor"
    );
    assert!(
        !requests.iter().any(|r| r.contains("/conversations.list")),
        "membership list must not use conversations.list"
    );
}

#[test]
fn list_pages_users_list_until_slack_returns_no_further_page() {
    let server = mock_slack(|request| {
        if request.contains("/users.conversations") {
            r#"{"ok":true,"channels":[
              {"id":"D1","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UBE"}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/users.list") && request.contains("cursor=users-2") {
            r#"{"ok":true,"members":[
              {"id":"UBE","name":"be","profile":{"display_name":"Bea","real_name":"Bea Example"}}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/users.list") {
            r#"{"ok":true,"members":[
              {"id":"UADA","name":"ada","profile":{"display_name":"Ada","real_name":"Ada Example"}}
            ],"response_metadata":{"next_cursor":"users-2"}}"#
                .into()
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    });
    let provider = provider(&server);

    provider.list_conversations().expect("list");

    let requests = server.requests.lock().expect("requests").clone();
    assert!(
        requests.iter().any(|r| r.contains("/users.list")),
        "membership list must page users.list"
    );
    assert!(
        requests
            .iter()
            .any(|r| r.contains("/users.list") && r.contains("cursor=users-2")),
        "users.list must follow next_cursor"
    );
}

#[test]
fn im_maps_to_direct_with_other_participant_display_name() {
    use xbabel_core::ConversationKind;
    let server = mock_slack(|request| {
        if request.contains("/users.conversations") {
            r#"{"ok":true,"channels":[
              {"id":"D1","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UADA"}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/users.list") {
            r#"{"ok":true,"members":[
              {"id":"UADA","name":"ada","profile":{"display_name":"Ada Lovelace","real_name":"Ada"}}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    });
    let provider = provider(&server);

    let listed = provider.list_conversations().expect("list");

    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].kind, ConversationKind::Direct);
    assert_eq!(listed[0].title, "Ada Lovelace");
}

#[test]
fn im_title_falls_back_to_user_id_when_display_name_is_missing() {
    let server = mock_slack(|request| {
        if request.contains("/users.conversations") {
            r#"{"ok":true,"channels":[
              {"id":"D1","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UMISSING"}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/users.list") {
            r#"{"ok":true,"members":[
              {"id":"UMISSING","name":"","profile":{"display_name":"","real_name":""}}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    });
    let provider = provider(&server);

    let listed = provider.list_conversations().expect("list");

    assert_eq!(listed[0].title, "UMISSING");
}

#[test]
fn mpim_maps_to_group_with_other_participant_names_without_signed_in_user() {
    use xbabel_core::ConversationKind;
    let server = mock_slack(|request| {
        if request.contains("/auth.test") {
            r#"{"ok":true,"team":"Example","team_id":"T1","user_id":"USELF"}"#.into()
        } else if request.contains("/users.conversations") {
            r#"{"ok":true,"channels":[
              {"id":"Gmpim","name":"mpdm-ada-bea-joe-1","is_im":false,"is_mpim":true,"is_private":true}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/users.list") {
            r#"{"ok":true,"members":[
              {"id":"UADA","profile":{"display_name":"Ada"}},
              {"id":"UBEA","profile":{"display_name":"Bea"}},
              {"id":"USELF","profile":{"display_name":"Joe"}}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/conversations.members") {
            r#"{"ok":true,"members":["UADA","UBEA","USELF"],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    });
    let provider = provider(&server);

    let listed = provider.list_conversations().expect("list");

    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].kind, ConversationKind::Group);
    assert_eq!(listed[0].title, "Ada, Bea");
}

#[test]
fn private_channel_maps_to_group_with_the_channel_name() {
    use xbabel_core::ConversationKind;
    let server = mock_slack(|request| {
        if request.contains("/users.conversations") {
            r#"{"ok":true,"channels":[
              {"id":"G1","name":"ops","is_im":false,"is_mpim":false,"is_private":true}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/users.list") {
            r#"{"ok":true,"members":[],"response_metadata":{"next_cursor":""}}"#.into()
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    });
    let provider = provider(&server);

    let listed = provider.list_conversations().expect("list");

    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].kind, ConversationKind::Group);
    assert_eq!(listed[0].title, "ops");
}

#[test]
fn public_channel_is_dropped_from_the_membership_list() {
    let server = mock_slack(|request| {
        if request.contains("/users.conversations") {
            r#"{"ok":true,"channels":[
              {"id":"D1","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UADA"},
              {"id":"C9","name":"general","is_im":false,"is_mpim":false,"is_private":false}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/users.list") {
            r#"{"ok":true,"members":[
              {"id":"UADA","profile":{"display_name":"Ada"}}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    });
    let provider = provider(&server);

    let listed = provider.list_conversations().expect("list");

    assert!(listed.iter().all(|c| c.id != "C9"));
    assert_eq!(listed.len(), 1);
}

#[test]
fn begin_background_inbox_refresh_returns_before_list_finishes() {
    use std::time::{Duration, Instant};
    let server = mock_slack(|request| {
        thread::sleep(Duration::from_millis(150));
        if request.contains("/users.conversations") {
            r#"{"ok":true,"channels":[
              {"id":"D1","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UADA"}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/users.list") {
            r#"{"ok":true,"members":[
              {"id":"UADA","profile":{"display_name":"Ada"}}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    });
    let provider = provider(&server);

    let started = Instant::now();
    assert!(provider.begin_background_inbox_refresh());
    assert!(
        started.elapsed() < Duration::from_millis(100),
        "begin must return before Slack list work finishes"
    );
}

#[test]
fn take_background_inbox_refresh_returns_finished_memberships() {
    use std::time::{Duration, Instant};
    let server = mock_slack(|request| {
        if request.contains("/users.conversations") {
            r#"{"ok":true,"channels":[
              {"id":"D1","name":"ada","is_im":true,"is_mpim":false,"is_private":true,"user":"UADA"}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else if request.contains("/users.list") {
            r#"{"ok":true,"members":[
              {"id":"UADA","profile":{"display_name":"Ada"}}
            ],"response_metadata":{"next_cursor":""}}"#
                .into()
        } else {
            r#"{"ok":false,"error":"unknown_method"}"#.into()
        }
    });
    let provider = provider(&server);

    assert!(provider.begin_background_inbox_refresh());
    let deadline = Instant::now() + Duration::from_secs(5);
    let listed = loop {
        if let Some(result) = provider.take_background_inbox_refresh() {
            break result.expect("refresh");
        }
        if Instant::now() > deadline {
            panic!("background inbox refresh did not finish");
        }
        thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, "D1");
    assert_eq!(listed[0].title, "Ada");
}
