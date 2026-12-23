//! A Matrix homeserver on this machine that answers with recorded JSON, for the real
//! `matrix-sdk` session backend. The Hub tests of `xbabel-app` use it too.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::thread;

/// The room every recorded answer is about.
pub const ROOM: &str = "!ops:example.test";
/// The signed-in user of the recorded **Session**.
pub const OWN_USER: &str = "@joe:example.test";

/// Answers every request with what `respond` returns for its path; returns the base URL.
pub fn serve(respond: impl Fn(&str) -> String + Send + 'static) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let base = format!("http://{}", listener.local_addr().expect("address"));
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut reader = BufReader::new(stream);
            let mut request = String::new();
            let mut length = 0usize;
            let mut line = String::new();
            while reader.read_line(&mut line).unwrap_or(0) > 2 {
                if request.is_empty() {
                    request = line.clone();
                } else if let Some((name, value)) = line.split_once(':')
                    && name.eq_ignore_ascii_case("content-length")
                {
                    length = value.trim().parse().unwrap_or(0);
                }
                line.clear();
            }
            let mut body = vec![0u8; length];
            let _ = reader.read_exact(&mut body);
            let payload = respond(request.split_whitespace().nth(1).unwrap_or_default());
            let _ = write!(
                reader.get_mut(),
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
        }
    });
    base
}

fn member(user: &str, display_name: Option<&str>) -> String {
    let name = display_name.map_or_else(String::new, |name| format!(r#","displayname":"{name}""#));
    format!(
        r#"{{"type":"m.room.member","state_key":"{user}","sender":"{user}","event_id":"$member-{user}","origin_server_ts":1793788000000,"content":{{"membership":"join"{name}}}}}"#
    )
}

/// A recorded `m.room.message`, sent at `sent_millis`.
pub fn text_event(id: &str, sender: &str, sent_millis: u64, body: &str) -> String {
    format!(
        r#"{{"type":"m.room.message","room_id":"{ROOM}","event_id":"{id}","sender":"{sender}","origin_server_ts":{sent_millis},"content":{{"msgtype":"m.text","body":"{body}"}}}}"#
    )
}

/// A homeserver with one joined room of Ada, `@ben` (no display name) and the signed-in user.
/// `events` is the history, oldest first.
pub fn homeserver(encrypted: bool, events: Vec<String>) -> String {
    let mut state = vec![
        format!(
            r#"{{"type":"m.room.create","state_key":"","sender":"{OWN_USER}","event_id":"$create","origin_server_ts":1793788000000,"content":{{"creator":"{OWN_USER}","room_version":"10"}}}}"#
        ),
        member("@ada:example.test", Some("Ada Example")),
        member("@ben:example.test", None),
        member(OWN_USER, Some("Joe Example")),
    ];
    if encrypted {
        state.push(format!(
            r#"{{"type":"m.room.encryption","state_key":"","sender":"{OWN_USER}","event_id":"$encryption","origin_server_ts":1793788000000,"content":{{"algorithm":"m.megolm.v1.aes-sha2"}}}}"#
        ));
    }
    let sync = format!(
        r#"{{"next_batch":"s1","rooms":{{"join":{{"{ROOM}":{{"state":{{"events":[{}]}},"timeline":{{"events":[],"limited":false}}}}}}}}}}"#,
        state.join(",")
    );
    let newest_first: Vec<String> = events.into_iter().rev().collect();
    let page = format!(r#"{{"start":"t0","chunk":[{}]}}"#, newest_first.join(","));
    serve(move |path| {
        if path.contains("/versions") {
            r#"{"versions":["v1.11"]}"#.into()
        } else if path.contains("/whoami") {
            format!(r#"{{"user_id":"{OWN_USER}","device_id":"DEVICE"}}"#)
        } else if path.contains("/sync") {
            sync.clone()
        } else if path.contains("/messages") {
            page.clone()
        } else {
            "{}".into()
        }
    })
}
