//! Throwaway Slack chat spike — maps Slack Web API onto xbabel `ChatProvider`.
//!
//! Dry-run (default): print contract mapping + OAuth URL shape.
//! Mock: `SLACK_MOCK=1` — local HTTP for list/history/send parse + filter.
//! Live: `SLACK_USER_TOKEN=xoxp-…` — never commit tokens.
//!
//! ```text
//! SLACK_USER_TOKEN=xoxp-…
//! SLACK_SEND_CHANNEL=C… or D…   # optional
//! SLACK_SEND_TEXT=xbabel spike ping
//! SLACK_MOCK=1
//! SLACK_CLIENT_ID=…             # optional; prints authorize URL
//! ```

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use serde_json::{Value, json};
use std::env;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;
use std::time::Duration;
use url::form_urlencoded;

fn main() -> Result<()> {
    println!("=== xbabel spike: slack-chat (Web API + OAuth v2) ===\n");
    print_mapping();
    print_oauth_shape();

    if env::var_os("SLACK_MOCK").is_some() {
        println!("\n--- MOCK: local conversations.list / history / postMessage ---\n");
        run_mock_session()?;
        println!("MOCK OK — filter kept IM/private; dropped public general.");
        return Ok(());
    }

    match env::var("SLACK_USER_TOKEN") {
        Ok(token) if !token.is_empty() => {
            println!("\n--- LIVE: conversations.list (+ optional history/send) ---\n");
            run_live(&token, "https://slack.com/api")?;
        }
        _ => {
            println!(
                "\nDRY RUN OK — no SLACK_USER_TOKEN.\n\
                 Live: SLACK_USER_TOKEN=xoxp-…\n\
                 Optional: SLACK_SEND_CHANNEL SLACK_SEND_TEXT\n\
                 Offline parse probe: SLACK_MOCK=1 cargo run\n"
            );
        }
    }
    Ok(())
}

fn print_mapping() {
    println!("Hub ChatProvider   →  Slack Web API");
    println!("-----------------  ----------------");
    println!("session_health     →  auth.test (ok + team/user)");
    println!("list_conversations →  conversations.list types=im,mpim,private_channel");
    println!("latest_messages    →  conversations.history");
    println!("send_text          →  chat.postMessage");
    println!("mark_read          →  conversations.mark");
    println!();
    println!("Filter (grill): IM + MPIM + private_channel only — no public_channel.");
    println!("Updates v1: Hub refresh polling — no Socket Mode.");
    println!("HTTP: reqwest + hand-rolled JSON (no heavy Slack SDK).");
}

fn print_oauth_shape() {
    let client_id = env::var("SLACK_CLIENT_ID").unwrap_or_else(|_| "YOUR_CLIENT_ID".into());
    let redirect = "http://127.0.0.1:0/callback";
    let user_scopes = [
        "groups:read",
        "groups:history",
        "im:read",
        "im:history",
        "mpim:read",
        "mpim:history",
        "chat:write",
        "users:read",
    ]
    .join(",");
    let mut auth = url::Url::parse("https://slack.com/oauth/v2/authorize").expect("url");
    {
        let mut q = auth.query_pairs_mut();
        q.append_pair("client_id", &client_id);
        q.append_pair("user_scope", &user_scopes);
        q.append_pair("scope", "");
        q.append_pair("redirect_uri", redirect);
        q.append_pair("state", "xbabel-spike-state");
    }
    println!();
    println!("OAuth v2 (grill): Loopback PKCE primary + token-paste fallback.");
    println!("Authorize URL shape:\n  {auth}");
    println!("Token exchange: POST https://slack.com/api/oauth.v2.access");
    println!("  body: code + client_id + client_secret (keyring) + code_verifier (PKCE)");
    println!("Config non-secrets: team_id, team_name, user_id; tokens only SecretStore.");
    println!("Finding: Slack still expects client_secret on oauth.v2.access even with PKCE.");
}

fn run_mock_session() -> Result<()> {
    let auth = serve_once(json!({
        "ok": true,
        "team": "Example",
        "user": "joe",
        "team_id": "TMOCK",
        "user_id": "UJOE"
    }))?;
    let list = serve_once(json!({
        "ok": true,
        "channels": [
            { "id": "D001", "name": "ada", "is_im": true, "is_private": true, "is_mpim": false, "is_channel": false, "user": "UADA" },
            { "id": "G001", "name": "secret-ops", "is_im": false, "is_private": true, "is_mpim": false, "is_channel": true },
            { "id": "C999", "name": "general", "is_im": false, "is_private": false, "is_mpim": false, "is_channel": true }
        ]
    }))?;
    let hist = serve_once(json!({
        "ok": true,
        "messages": [ { "ts": "1.0", "text": "hello from mock", "user": "UADA" } ]
    }))?;
    let send = serve_once(json!({ "ok": true, "ts": "2.0", "channel": "D001" }))?;

    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()?;

    let health: AuthTest = slack_get(&client, &auth, "auth.test", "mock-token", &[])?;
    println!(
        "auth.test ok team={} ({}) user={} ({})",
        health.team, health.team_id, health.user, health.user_id
    );

    let listed: ConversationsList = slack_get(
        &client,
        &list,
        "conversations.list",
        "mock-token",
        &[("types", "im,mpim,private_channel"), ("exclude_archived", "true")],
    )?;
    let kept = filter_conversations(&listed.channels);
    for c in &kept {
        println!(
            "keep id={} title={} kind={}",
            c.id,
            c.title(),
            c.kind_label()
        );
    }
    assert!(kept.iter().all(|c| c.id != "C999"), "public must be filtered");
    assert_eq!(kept.len(), 2, "expect IM + private channel");

    let history: History = slack_get(
        &client,
        &hist,
        "conversations.history",
        "mock-token",
        &[("channel", "D001"), ("limit", "5")],
    )?;
    println!(
        "history[0] = {}",
        history.messages.first().map(|m| m.text.as_str()).unwrap_or("")
    );

    let posted: PostMessage = slack_post_form(
        &client,
        &send,
        "chat.postMessage",
        "mock-token",
        &[("channel", "D001"), ("text", "xbabel spike ping")],
    )?;
    println!("postMessage ts={}", posted.ts.unwrap_or_default());
    Ok(())
}

fn serve_once(body: Value) -> Result<String> {
    let listener = TcpListener::bind("127.0.0.1:0").context("bind")?;
    let port = listener.local_addr()?.port();
    thread::spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buf = [0u8; 8192];
            let _ = stream.read(&mut buf);
            let payload = body.to_string();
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

fn run_live(token: &str, api_base: &str) -> Result<()> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()?;

    let health: AuthTest = slack_get(&client, api_base, "auth.test", token, &[])?;
    if !health.ok {
        bail!("auth.test failed: {:?}", health.error);
    }
    println!(
        "auth.test ok team={} ({}) user={} ({})",
        health.team, health.team_id, health.user, health.user_id
    );

    let listed: ConversationsList = slack_get(
        &client,
        api_base,
        "conversations.list",
        token,
        &[
            ("types", "im,mpim,private_channel"),
            ("exclude_archived", "true"),
            ("limit", "100"),
        ],
    )?;
    if !listed.ok {
        bail!("conversations.list failed: {:?}", listed.error);
    }
    let kept = filter_conversations(&listed.channels);
    println!("listed kept={} (im/mpim/private)", kept.len());
    for c in kept.iter().take(15) {
        println!("  {} | {} | {}", c.id, c.kind_label(), c.title());
    }

    if let Some(channel) = env::var("SLACK_SEND_CHANNEL").ok().filter(|s| !s.is_empty()) {
        let history: History = slack_get(
            &client,
            api_base,
            "conversations.history",
            token,
            &[("channel", channel.as_str()), ("limit", "5")],
        )?;
        if history.ok {
            for m in history.messages.iter().take(5) {
                println!("  hist {} | {}", m.ts, m.text.replace('\n', " "));
            }
        } else {
            println!("history WARN: {:?}", history.error);
        }

        if let Ok(text) = env::var("SLACK_SEND_TEXT") {
            let posted: PostMessage = slack_post_form(
                &client,
                api_base,
                "chat.postMessage",
                token,
                &[("channel", channel.as_str()), ("text", text.as_str())],
            )?;
            if posted.ok {
                println!("postMessage ok ts={}", posted.ts.unwrap_or_default());
            } else {
                println!("postMessage WARN: {:?}", posted.error);
            }
        }
    }
    Ok(())
}

#[derive(Debug, Deserialize)]
struct AuthTest {
    ok: bool,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    team: String,
    #[serde(default)]
    user: String,
    #[serde(default)]
    team_id: String,
    #[serde(default)]
    user_id: String,
}

#[derive(Debug, Deserialize)]
struct ConversationsList {
    ok: bool,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    channels: Vec<SlackConversation>,
}

#[derive(Debug, Deserialize, Clone)]
struct SlackConversation {
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    is_im: bool,
    #[serde(default)]
    is_mpim: bool,
    #[serde(default)]
    is_private: bool,
    #[serde(default)]
    user: Option<String>,
}

impl SlackConversation {
    fn title(&self) -> String {
        if self.is_im {
            self.user.clone().unwrap_or_else(|| self.name.clone())
        } else if self.name.is_empty() {
            self.id.clone()
        } else {
            format!("#{}", self.name)
        }
    }

    fn kind_label(&self) -> &'static str {
        if self.is_im {
            "direct"
        } else if self.is_mpim {
            "group"
        } else {
            "channel"
        }
    }

    fn keep(&self) -> bool {
        self.is_im || self.is_mpim || self.is_private
    }
}

fn filter_conversations(rows: &[SlackConversation]) -> Vec<SlackConversation> {
    rows.iter().filter(|c| c.keep()).cloned().collect()
}

#[derive(Debug, Deserialize)]
struct History {
    ok: bool,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    messages: Vec<SlackMessage>,
}

#[derive(Debug, Deserialize)]
struct SlackMessage {
    #[serde(default)]
    ts: String,
    #[serde(default)]
    text: String,
}

#[derive(Debug, Deserialize)]
struct PostMessage {
    ok: bool,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    ts: Option<String>,
}

fn slack_get<T: for<'de> Deserialize<'de>>(
    client: &reqwest::blocking::Client,
    api_base: &str,
    method: &str,
    token: &str,
    params: &[(&str, &str)],
) -> Result<T> {
    let mut url = format!("{api_base}/{method}");
    if !params.is_empty() {
        let qs: String = form_urlencoded::Serializer::new(String::new())
            .extend_pairs(params.iter().copied())
            .finish();
        url.push('?');
        url.push_str(&qs);
    }
    let resp = client
        .get(&url)
        .header("Authorization", format!("Bearer {token}"))
        .send()
        .with_context(|| format!("GET {method}"))?;
    let status = resp.status();
    let text = resp.text()?;
    if !status.is_success() {
        bail!("{method} HTTP {status}: {text}");
    }
    serde_json::from_str(&text).with_context(|| format!("{method} json: {text}"))
}

fn slack_post_form<T: for<'de> Deserialize<'de>>(
    client: &reqwest::blocking::Client,
    api_base: &str,
    method: &str,
    token: &str,
    params: &[(&str, &str)],
) -> Result<T> {
    let url = format!("{api_base}/{method}");
    let resp = client
        .post(&url)
        .header("Authorization", format!("Bearer {token}"))
        .form(params)
        .send()
        .with_context(|| format!("POST {method}"))?;
    let status = resp.status();
    let text = resp.text()?;
    if !status.is_success() {
        bail!("{method} HTTP {status}: {text}");
    }
    serde_json::from_str(&text).with_context(|| format!("{method} json: {text}"))
}
