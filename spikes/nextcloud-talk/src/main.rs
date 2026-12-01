//! Throwaway Nextcloud Talk spike — maps Spreed OCS onto xbabel `ChatProvider`.
//!
//! Dry-run (default): print contract mapping.
//! Mock: `NC_MOCK=1` — local OCS JSON for room list / chat / send / read.
//! Live: `NC_URL` + `NC_USER` + `NC_APP_PASSWORD` — never commit secrets.
//!
//! ```text
//! NC_URL=https://cloud.example.com
//! NC_USER=joe
//! NC_APP_PASSWORD=xxxx-xxxx-xxxx-xxxx
//! NC_SEND_TOKEN=roomtoken   # optional
//! NC_SEND_TEXT=xbabel spike ping
//! NC_MOCK=1
//! ```

use anyhow::{Context, Result, bail};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as B64;
use serde::Deserialize;
use serde_json::{Value, json};
use std::env;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

fn main() -> Result<()> {
    println!("=== xbabel spike: nextcloud-talk (Spreed OCS) ===\n");
    print_mapping();

    if env::var_os("NC_MOCK").is_some() {
        println!("\n--- MOCK: room list / chat history / send / read ---\n");
        run_mock_session()?;
        println!("MOCK OK — kept 1:1 + group; dropped public + changelog.");
        return Ok(());
    }

    let url = env::var("NC_URL").ok();
    let user = env::var("NC_USER").ok();
    let pass = env::var("NC_APP_PASSWORD").ok();
    match (url, user, pass) {
        (Some(base), Some(user), Some(pass))
            if !base.is_empty() && !user.is_empty() && !pass.is_empty() =>
        {
            println!("\n--- LIVE: list rooms (+ optional history/send) ---\n");
            run_live(base.trim_end_matches('/'), &user, &pass)?;
        }
        _ => {
            println!(
                "\nDRY RUN OK — no NC_URL/NC_USER/NC_APP_PASSWORD.\n\
                 Live: set those three (app password, not login password).\n\
                 Optional: NC_SEND_TOKEN NC_SEND_TEXT\n\
                 Offline parse probe: NC_MOCK=1 cargo run\n"
            );
        }
    }
    Ok(())
}

fn print_mapping() {
    println!("Hub ChatProvider   →  Nextcloud Talk (Spreed OCS)");
    println!("-----------------  --------------------------------");
    println!("session_health     →  GET /ocs/v2.php/cloud/user (or room list 200)");
    println!("list_conversations →  GET …/spreed/api/v4/room  (type 1+2 only)");
    println!("latest_messages    →  GET …/spreed/api/v1/chat/{{token}} lookIntoFuture=0");
    println!("send_text          →  POST …/spreed/api/v1/chat/{{token}} {{message}}");
    println!("mark_read          →  POST …/spreed/api/v1/chat/{{token}}/read");
    println!();
    println!("Auth (grill): Basic (username:app-password); OCS-APIRequest: true.");
    println!("Filter: room type 1 (one-to-one) + 2 (group); drop 3 public + 4 changelog.");
    println!("Calls: join URL → MeetingStage (not native WebRTC).");
    println!("HTTP: reqwest + hand-rolled JSON (no Talk SDK).");
}

/// Spreed conversation type constants (Talk docs).
fn keep_room_type(type_id: i64) -> bool {
    matches!(type_id, 1 | 2)
}

fn run_mock_session() -> Result<()> {
    let rooms = serve_once(json!({
        "ocs": {
            "meta": { "status": "ok", "statuscode": 200 },
            "data": [
                { "token": "tok1", "name": "Ada", "type": 1, "unreadMessages": 2,
                  "lastMessage": { "id": 10, "message": "hi" } },
                { "token": "tok2", "name": "Homelab Ops", "type": 2, "unreadMessages": 0,
                  "lastMessage": { "id": 11, "message": "deployed" } },
                { "token": "tok3", "name": "Public Lobby", "type": 3, "unreadMessages": 0 },
                { "token": "tok4", "name": "Changelog", "type": 4, "unreadMessages": 0 }
            ]
        }
    }))?;
    let hist = serve_once(json!({
        "ocs": {
            "meta": { "status": "ok", "statuscode": 200 },
            "data": [
                { "id": 1, "message": "hello from mock", "actorDisplayName": "Ada",
                  "messageType": "comment", "systemMessage": "" }
            ]
        }
    }))?;
    let send = serve_once(json!({
        "ocs": {
            "meta": { "status": "ok", "statuscode": 201 },
            "data": { "id": 2, "message": "xbabel spike ping" }
        }
    }))?;
    let read = serve_once(json!({
        "ocs": { "meta": { "status": "ok", "statuscode": 200 }, "data": [] }
    }))?;

    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()?;

    let listed = client.get(&rooms).send()?.error_for_status()?.json::<Value>()?;
    let data = listed
        .pointer("/ocs/data")
        .and_then(|v| v.as_array())
        .context("mock rooms")?;
    let mut kept = 0usize;
    let mut dropped = 0usize;
    for room in data {
        let type_id = room.get("type").and_then(|v| v.as_i64()).unwrap_or(-1);
        let name = room.get("name").and_then(|v| v.as_str()).unwrap_or("?");
        let token = room.get("token").and_then(|v| v.as_str()).unwrap_or("?");
        if keep_room_type(type_id) {
            kept += 1;
            println!("  keep type={type_id} {name} ({token})");
        } else {
            dropped += 1;
            println!("  drop type={type_id} {name}");
        }
    }
    if kept != 2 || dropped != 2 {
        bail!("expected keep=2 drop=2, got keep={kept} drop={dropped}");
    }

    let history = client
        .get(format!("{hist}?lookIntoFuture=0&limit=20&setReadMarker=0"))
        .send()?
        .error_for_status()?
        .json::<Value>()?;
    let msgs = history
        .pointer("/ocs/data")
        .and_then(|v| v.as_array())
        .context("mock history")?;
    println!("  history msgs={}", msgs.len());

    let posted = client
        .post(&send)
        .json(&json!({ "message": "xbabel spike ping" }))
        .send()?
        .error_for_status()?
        .json::<Value>()?;
    let code = posted
        .pointer("/ocs/meta/statuscode")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    if code != 201 && code != 200 {
        bail!("send statuscode={code}");
    }
    println!("  send ok statuscode={code}");

    let _ = client.post(&read).send()?.error_for_status()?;
    println!("  mark-read ok");
    Ok(())
}

fn run_live(base: &str, user: &str, pass: &str) -> Result<()> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()?;
    let auth = format!("Basic {}", B64.encode(format!("{user}:{pass}")));

    let rooms_url = format!("{base}/ocs/v2.php/apps/spreed/api/v4/room?format=json");
    let resp = client
        .get(&rooms_url)
        .header("Authorization", &auth)
        .header("OCS-APIRequest", "true")
        .header("Accept", "application/json")
        .send()
        .context("room list")?;
    let status = resp.status();
    let body = resp.text()?;
    if !status.is_success() {
        bail!("room list HTTP {status}: {body}");
    }
    let parsed: Value = serde_json::from_str(&body).context("room json")?;
    #[derive(Debug, Deserialize)]
    struct Room {
        token: String,
        #[serde(default)]
        name: String,
        #[serde(rename = "type")]
        type_id: i64,
        #[serde(default, rename = "unreadMessages")]
        unread: i64,
    }
    let rooms: Vec<Room> = serde_json::from_value(
        parsed
            .pointer("/ocs/data")
            .cloned()
            .unwrap_or(Value::Null),
    )
    .context("decode rooms")?;

    let mut kept = 0usize;
    let mut skipped = 0usize;
    for room in &rooms {
        if !keep_room_type(room.type_id) {
            skipped += 1;
            continue;
        }
        kept += 1;
        let kind = if room.type_id == 1 { "DM" } else { "Group" };
        println!(
            "  [{kind}] {} ({}) unread={}",
            if room.name.is_empty() {
                room.token.as_str()
            } else {
                room.name.as_str()
            },
            room.token,
            room.unread
        );
    }
    println!("kept={kept} skipped_publicish_or_changelog={skipped}");

    if let (Ok(token), Ok(text)) = (env::var("NC_SEND_TOKEN"), env::var("NC_SEND_TEXT")) {
        let send_url = format!("{base}/ocs/v2.php/apps/spreed/api/v1/chat/{token}?format=json");
        let resp = client
            .post(&send_url)
            .header("Authorization", &auth)
            .header("OCS-APIRequest", "true")
            .header("Accept", "application/json")
            .json(&json!({ "message": text }))
            .send()
            .context("send")?;
        let status = resp.status();
        let body = resp.text()?;
        if !status.is_success() {
            bail!("send HTTP {status}: {body}");
        }
        println!("sent ok → {token}");
    }

    println!("\nLIVE VERDICT: room list (+ optional send) maps cleanly to ChatProvider.");
    Ok(())
}

fn serve_once(body: Value) -> Result<String> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    let payload = body.to_string();
    thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buf = [0u8; 8192];
            let _ = stream.read(&mut buf);
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            );
            let _ = stream.write_all(resp.as_bytes());
        }
    });
    thread::sleep(Duration::from_millis(20));
    Ok(format!("http://127.0.0.1:{port}"))
}
