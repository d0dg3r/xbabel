//! Minimal Chrome DevTools Protocol (CDP) client over Chromium's DevTools pipe
//! (`--remote-debugging-pipe`, see [`crate::cdp_pipe`]). No TCP port is involved.

use std::time::{Duration, Instant};

use crate::ProviderError;
use crate::cdp_pipe::{self, DevtoolsId};
use serde::Deserialize;
use serde_json::{Value, json};

const CDP_TIMEOUT: Duration = Duration::from_secs(3);
/// A page command may wait for a promise in the page.
const PAGE_COMMAND_TIMEOUT: Duration = Duration::from_secs(30);
const PIPE_SCHEME: &str = "pipe://";

/// A page target of a browser. `web_socket_debugger_url` is its address on the pipe,
/// `pipe://<DevtoolsId>/<targetId>`; the name stays for the callers.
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

/// The Chromium-family browsers the **Hub** looks for, in this order.
pub const CHROMIUM_BINARIES: &[&str] = &[
    "/usr/bin/chromium",
    "/usr/bin/google-chrome-stable",
    "/usr/local/bin/google-chrome",
    "/usr/bin/google-chrome",
    "/usr/bin/brave",
    "/usr/bin/microsoft-edge-stable",
    "/usr/bin/microsoft-edge",
    "/usr/bin/vivaldi-stable",
    "/usr/bin/vivaldi",
];

/// The first of `candidates` that `exists` accepts.
pub fn first_present_binary(
    candidates: &[&'static str],
    exists: impl Fn(&std::path::Path) -> bool,
) -> Option<&'static str> {
    candidates
        .iter()
        .copied()
        .find(|candidate| exists(std::path::Path::new(candidate)))
}

/// Detects an installed Chromium-family binary suitable for isolated `--app` windows.
pub fn detect_chromium_binary() -> Option<&'static str> {
    if crate::flatpak::is_sandboxed() {
        let host = std::path::Path::new(crate::flatpak::HOST_ROOT);
        return first_present_binary(CHROMIUM_BINARIES, |path| {
            crate::flatpak::host_has(host, path)
        });
    }
    first_present_binary(CHROMIUM_BINARIES, std::path::Path::is_file)
}

/// The page targets of the browser behind `devtools`, from `Target.getTargets`.
pub fn query_page_targets(devtools: DevtoolsId) -> Result<Vec<CdpTarget>, ProviderError> {
    let pipe = cdp_pipe::lookup(devtools)
        .ok_or_else(|| ProviderError::new("DevTools-Pipe nicht verbunden"))?;
    let answer = pipe.call(None, "Target.getTargets", json!({}), CDP_TIMEOUT)?;
    let infos = answer["targetInfos"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    Ok(infos
        .iter()
        .filter(|info| info["type"] == "page")
        .filter_map(|info| {
            let id = info["targetId"].as_str()?.to_string();
            Some(CdpTarget {
                web_socket_debugger_url: format!("{PIPE_SCHEME}{devtools}/{id}"),
                id,
                target_type: "page".into(),
                title: info["title"].as_str().unwrap_or_default().to_string(),
                url: info["url"].as_str().unwrap_or_default().to_string(),
            })
        })
        .collect())
}

/// Polls the page targets until one appears or `timeout` elapses.
pub fn wait_for_page_target(
    devtools: DevtoolsId,
    timeout: Duration,
) -> Result<CdpTarget, ProviderError> {
    let deadline = Instant::now() + timeout;
    let mut last_err = String::from("kein CDP page target gefunden");
    while Instant::now() < deadline {
        match query_page_targets(devtools) {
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

/// Runs `method` on the page at `target` (`pipe://<DevtoolsId>/<targetId>`): attaches,
/// sends, detaches. The answer keeps the shape of a DevTools frame: `{"id", "result"}`.
pub fn send_cdp_command(
    target: &str,
    id: u64,
    method: &str,
    params: Value,
) -> Result<Value, ProviderError> {
    let (devtools, target_id) = target
        .strip_prefix(PIPE_SCHEME)
        .and_then(|rest| rest.split_once('/'))
        .and_then(|(devtools, target_id)| Some((devtools.parse::<DevtoolsId>().ok()?, target_id)))
        .ok_or_else(|| ProviderError::new("CDP-Ziel ist keine DevTools-Pipe"))?;
    let pipe = cdp_pipe::lookup(devtools)
        .ok_or_else(|| ProviderError::new("DevTools-Pipe nicht verbunden"))?;
    let session = pipe.attach(target_id, CDP_TIMEOUT)?;
    let result = pipe.call(Some(&session), method, params, PAGE_COMMAND_TIMEOUT);
    pipe.detach(&session);
    Ok(json!({"id": id, "result": result?}))
}
