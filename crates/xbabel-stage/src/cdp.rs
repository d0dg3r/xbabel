//! Minimal Chrome DevTools Protocol (CDP) HTTP + WebSocket client.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde_json::json;
use tungstenite::Message;
use xbabel_core::ProviderError;

const CDP_TIMEOUT: Duration = Duration::from_secs(3);

/// Minimal representation of a CDP target returned by `/json/list`.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct CdpTarget {
    pub id: String,
    #[serde(rename = "type")]
    pub target_type: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub url: String,
    #[serde(rename = "webSocketDebuggerUrl", default)]
    pub web_socket_debugger_url: String,
}

/// Detects an installed Chromium/Chrome binary suitable for isolated `--app` windows.
pub fn detect_chromium_binary() -> Option<&'static str> {
    [
        "/usr/bin/chromium",
        "/usr/bin/google-chrome-stable",
        "/usr/local/bin/google-chrome",
        "/usr/bin/google-chrome",
        "/usr/bin/brave",
    ]
    .into_iter()
    .find(|candidate| std::path::Path::new(candidate).is_file())
}

/// Picks an unused TCP port on localhost for `--remote-debugging-port`.
pub fn pick_free_port() -> Result<u16, ProviderError> {
    let listener = TcpListener::bind("127.0.0.1:0")
        .map_err(|err| ProviderError::new(format!("Freien CDP-Port binden fehlgeschlagen: {err}")))?;
    let port = listener
        .local_addr()
        .map_err(|err| ProviderError::new(format!("CDP-Port lesen fehlgeschlagen: {err}")))?
        .port();
    Ok(port)
}

/// Queries `http://127.0.0.1:<port>/json/list` without waiting for EOF on keep-alive sockets.
pub fn query_page_targets(port: u16) -> Result<Vec<CdpTarget>, ProviderError> {
    let mut stream = TcpStream::connect(("127.0.0.1", port))
        .map_err(|err| ProviderError::new(format!("CDP HTTP-Verbindung fehlgeschlagen: {err}")))?;
    let _ = stream.set_read_timeout(Some(CDP_TIMEOUT));
    let _ = stream.set_write_timeout(Some(CDP_TIMEOUT));

    let request = format!(
        "GET /json/list HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAccept: application/json\r\nConnection: close\r\n\r\n"
    );
    stream
        .write_all(request.as_bytes())
        .map_err(|err| ProviderError::new(format!("CDP HTTP-Request fehlgeschlagen: {err}")))?;
    let _ = stream.flush();

    let body = read_http_body(&mut stream)?;
    let targets: Vec<CdpTarget> = serde_json::from_slice(&body)
        .map_err(|err| ProviderError::new(format!("CDP /json/list JSON ungültig: {err}")))?;

    Ok(targets
        .into_iter()
        .filter(|target| target.target_type == "page" && !target.web_socket_debugger_url.is_empty())
        .collect())
}

/// Polls `/json/list` until at least one `page` target appears or `timeout` elapses.
pub fn wait_for_page_target(port: u16, timeout: Duration) -> Result<CdpTarget, ProviderError> {
    let deadline = Instant::now() + timeout;
    let mut last_err = String::from("kein CDP page target gefunden");
    while Instant::now() < deadline {
        match query_page_targets(port) {
            Ok(targets) if !targets.is_empty() => return Ok(targets.into_iter().next().unwrap()),
            Ok(_) => last_err = String::from("CDP liefert noch kein page target"),
            Err(err) => last_err = err.message,
        }
        std::thread::sleep(Duration::from_millis(80));
    }
    Err(ProviderError::new(last_err))
}

/// Navigates an open CDP page target to `url` via `Page.navigate`.
pub fn cdp_navigate(ws_url: &str, url: &str) -> Result<(), ProviderError> {
    let _ = send_cdp_command(ws_url, 1, "Page.navigate", json!({ "url": url }))?;
    Ok(())
}

/// Best-effort microphone mute toggle inside Teams, Jitsi, Meet, Zoom, Nextcloud Talk, or BBB.
pub fn cdp_toggle_mute(ws_url: &str) -> Result<String, ProviderError> {
    let script = r#"(() => {
        const selectors = [
            '[data-tid="toggle-mute"]',
            '#microphone-button',
            'button[aria-label*="Mute" i]',
            'button[aria-label*="Unmute" i]',
            'button[aria-label*="Stumm" i]',
            'button[aria-label*="Mikro" i]',
            'button[aria-label*="microphone" i]',
            'button[title*="microphone" i]',
            'button[title*="Mikro" i]',
            '.toolbox-button[aria-label*="mic" i]'
        ];
        for (const sel of selectors) {
            const btn = document.querySelector(sel);
            if (btn) {
                btn.click();
                const label = btn.getAttribute('aria-label') || btn.getAttribute('title') || sel;
                return 'clicked:' + label.slice(0, 32);
            }
        }
        return 'not-found';
    })()"#;

    let response = send_cdp_command(
        ws_url,
        2,
        "Runtime.evaluate",
        json!({
            "expression": script,
            "returnByValue": true
        }),
    )?;

    Ok(response["result"]["result"]["value"]
        .as_str()
        .unwrap_or("ok")
        .to_string())
}

pub fn send_cdp_command(
    ws_url: &str,
    id: u64,
    method: &str,
    params: serde_json::Value,
) -> Result<serde_json::Value, ProviderError> {
    let (mut socket, _) = tungstenite::connect(ws_url)
        .map_err(|err| ProviderError::new(format!("CDP WebSocket-Verbindung fehlgeschlagen: {err}")))?;
    let payload = json!({
        "id": id,
        "method": method,
        "params": params
    })
    .to_string();
    socket
        .send(Message::Text(payload.into()))
        .map_err(|err| ProviderError::new(format!("CDP-Befehl senden fehlgeschlagen: {err}")))?;

    loop {
        let msg = socket
            .read()
            .map_err(|err| ProviderError::new(format!("CDP-Antwort lesen fehlgeschlagen: {err}")))?;
        let text = match msg {
            Message::Text(txt) => txt.to_string(),
            Message::Binary(bin) => String::from_utf8_lossy(&bin).to_string(),
            Message::Ping(_) | Message::Pong(_) => continue,
            Message::Close(_) => {
                return Err(ProviderError::new(
                    "CDP WebSocket vor Antwort geschlossen",
                ));
            }
            Message::Frame(_) => continue,
        };
        let value: serde_json::Value = serde_json::from_str(&text)
            .map_err(|err| ProviderError::new(format!("CDP JSON-Antwort ungültig: {err}")))?;
        if value.get("id").and_then(|v| v.as_u64()) == Some(id) {
            if let Some(err_obj) = value.get("error") {
                return Err(ProviderError::new(format!("CDP Fehler: {err_obj}")));
            }
            let _ = socket.close(None);
            return Ok(value);
        }
    }
}

fn read_http_body(stream: &mut TcpStream) -> Result<Vec<u8>, ProviderError> {
    let mut raw = Vec::new();
    let mut chunk = [0u8; 2048];
    let header_end = loop {
        let n = stream
            .read(&mut chunk)
            .map_err(|err| ProviderError::new(format!("CDP HTTP-Antwort lesen fehlgeschlagen: {err}")))?;
        if n == 0 {
            break find_header_end(&raw).ok_or_else(|| {
                ProviderError::new("CDP HTTP-Antwort unvollständig (Header-Ende fehlt)")
            })?;
        }
        raw.extend_from_slice(&chunk[..n]);
        if let Some(pos) = find_header_end(&raw) {
            break pos;
        }
    };

    let header_text = String::from_utf8_lossy(&raw[..header_end]);
    let content_length = parse_content_length(&header_text);
    let mut body = raw[header_end..].to_vec();

    if let Some(expected_len) = content_length {
        while body.len() < expected_len {
            let n = stream.read(&mut chunk).map_err(|err| {
                ProviderError::new(format!("CDP HTTP-Body lesen fehlgeschlagen: {err}"))
            })?;
            if n == 0 {
                break;
            }
            body.extend_from_slice(&chunk[..n]);
        }
        body.truncate(expected_len);
        return Ok(body);
    }

    loop {
        let n = match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => n,
            Err(_) => break,
        };
        body.extend_from_slice(&chunk[..n]);
    }
    Ok(body)
}

fn find_header_end(bytes: &[u8]) -> Option<usize> {
    bytes
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .map(|idx| idx + 4)
}

fn parse_content_length(headers: &str) -> Option<usize> {
    for line in headers.lines() {
        if let Some((name, val)) = line.split_once(':')
            && name.trim().eq_ignore_ascii_case("content-length")
        {
            return val.trim().parse::<usize>().ok();
        }
    }
    None
}
