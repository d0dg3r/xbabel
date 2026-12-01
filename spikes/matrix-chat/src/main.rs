//! Throwaway Matrix chat spike — maps `matrix-sdk` onto xbabel `ChatProvider`.
//!
//! Dry-run (default): compile + print contract mapping, no network.
//! Live: set env and optionally send one line.
//!
//! ```text
//! MATRIX_HOMESERVER=https://matrix.example.com
//! MATRIX_USER_ID=@joe:example.com
//! MATRIX_DEVICE_ID=XBABELSPIKE
//! MATRIX_ACCESS_TOKEN=syt_…
//! MATRIX_SEND_ROOM=!optional:example.com   # optional
//! MATRIX_SEND_TEXT=xbabel spike ping       # optional
//! ```

use anyhow::{Context, Result, bail};
use matrix_sdk::authentication::matrix::MatrixSession;
use matrix_sdk::config::SyncSettings;
use matrix_sdk::ruma::events::room::message::RoomMessageEventContent;
use matrix_sdk::ruma::{OwnedDeviceId, OwnedRoomId, OwnedUserId};
use matrix_sdk::{Client, RoomState, SessionMeta, SessionTokens};
use std::env;
use std::time::Duration;
use url::Url;

#[tokio::main]
async fn main() -> Result<()> {
    println!("=== xbabel spike: matrix-chat (matrix-sdk) ===\n");
    print_mapping();

    let homeserver = env::var("MATRIX_HOMESERVER").ok();
    let user_id = env::var("MATRIX_USER_ID").ok();
    let device_id = env::var("MATRIX_DEVICE_ID").ok();
    let access_token = env::var("MATRIX_ACCESS_TOKEN").ok();

    match (homeserver, user_id, device_id, access_token) {
        (Some(hs), Some(uid), Some(did), Some(token)) => {
            println!("\n--- LIVE: restore_session + sync_once + list rooms ---\n");
            run_live(&hs, &uid, &did, &token).await?;
        }
        _ => {
            println!(
                "\nDRY RUN OK — no MATRIX_* env. Compile proves API surface.\n\
                 For live: MATRIX_HOMESERVER MATRIX_USER_ID MATRIX_DEVICE_ID MATRIX_ACCESS_TOKEN\n\
                 Optional send: MATRIX_SEND_ROOM MATRIX_SEND_TEXT\n"
            );
        }
    }
    Ok(())
}

fn print_mapping() {
    println!("Hub ChatProvider  →  matrix-sdk");
    println!("----------------  ---------------");
    println!("session_health    →  Client + restored MatrixSession (token/device)");
    println!("list_conversations→  Client::joined_rooms + Room::is_direct / join_rule filter");
    println!("latest_messages   →  Room::messages(MessagesOptions::backward())");
    println!("send_text         →  Room::send(RoomMessageEventContent::text_plain)");
    println!("mark_read         →  Room::read_receipt / timeline mark (ticket detail)");
    println!();
    println!("Auth v1 (grill): homeserver URL + access token in keyring.");
    println!("Spike finding: restore_session ALSO needs user_id + device_id");
    println!("  (store user_id/device_id in config.toml; token only in SecretStore).");
    println!();
    println!("Room policy: keep is_direct OR non-public join; skip world-readable lobbies.");
    println!("E2EE: feature e2e-encryption on; decrypt best-effort; else Hub fallback copy.");
}

async fn run_live(homeserver: &str, user_id: &str, device_id: &str, access_token: &str) -> Result<()> {
    let url = Url::parse(homeserver).context("MATRIX_HOMESERVER URL")?;
    let client = Client::builder()
        .homeserver_url(url)
        .build()
        .await
        .context("Client::builder")?;

    let session = MatrixSession {
        meta: SessionMeta {
            user_id: user_id
                .parse::<OwnedUserId>()
                .context("MATRIX_USER_ID")?,
            device_id: OwnedDeviceId::from(device_id),
        },
        tokens: SessionTokens {
            access_token: access_token.to_owned(),
            refresh_token: None,
        },
    };
    client
        .restore_session(session)
        .await
        .context("restore_session")?;

    // Short timeout — first sync can be large; spike only needs room catalogue.
    let settings = SyncSettings::default().timeout(Duration::from_secs(10));
    match client.sync_once(settings).await {
        Ok(resp) => println!(
            "sync_once ok | next_batch={}… | rooms_joined={}",
            &resp.next_batch[..resp.next_batch.len().min(12)],
            client.joined_rooms().len()
        ),
        Err(err) => println!("sync_once WARN (continuing with store): {err}"),
    }

    let mut kept = 0usize;
    let mut skipped_public = 0usize;
    for room in client.joined_rooms() {
        if room.state() != RoomState::Joined {
            continue;
        }
        let direct = room.is_direct().await.unwrap_or(false);
        let encrypted = room.encryption_state().is_encrypted();
        let name = room
            .display_name()
            .await
            .map(|n| n.to_string())
            .unwrap_or_else(|_| room.room_id().to_string());
        let join_rule = format!("{:?}", room.join_rule());
        let is_publicish = join_rule.to_ascii_lowercase().contains("public");

        if !direct && is_publicish {
            skipped_public += 1;
            continue;
        }

        kept += 1;
        let kind = if direct { "DM" } else { "Group" };
        let enc = if encrypted { "e2ee" } else { "plain" };
        println!(
            "  [{kind}/{enc}] {}  ({})",
            name,
            room.room_id()
        );
    }
    println!("kept={kept} skipped_publicish={skipped_public}");

    if let (Ok(room_id), Ok(text)) = (env::var("MATRIX_SEND_ROOM"), env::var("MATRIX_SEND_TEXT")) {
        let owned: OwnedRoomId = room_id.parse().context("MATRIX_SEND_ROOM")?;
        let Some(room) = client.get_room(&owned) else {
            bail!("room {owned} not in joined set after sync");
        };
        room.send(RoomMessageEventContent::text_plain(text))
            .await
            .context("send")?;
        println!("sent ok → {owned}");
    }

    println!("\nLIVE VERDICT: restore + list (+ optional send) maps cleanly to ChatProvider.");
    Ok(())
}
