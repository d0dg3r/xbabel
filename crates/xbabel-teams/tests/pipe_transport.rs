//! The Teams Engine's tabs over the DevTools pipe (cdp-pipe 03, audit B1).

use std::time::Duration;

use serde_json::json;
use xbabel_teams::pipe_transport::open_tab;

#[path = "support/stand_in_browser.rs"]
mod stand_in;

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime")
}

#[test]
fn a_pipe_tab_answers_the_engines_calls_from_the_pages_own_session() {
    let devtools = stand_in::stand_in_browser(|_method, _params| json!({}));
    let pipe = xbabel_core::cdp_pipe::lookup(devtools).expect("pipe");
    let runtime = runtime();
    runtime.block_on(async {
        let (control, _) = open_tab(pipe, "teams-page-1", false).await.expect("tab");
        let answer = control
            .call("Runtime.evaluate", json!({"expression": "1"}))
            .await;
        assert!(answer.is_ok(), "{answer:?}");
    });
}

/// A Chromium to start on the pipe: the system one, or the one Playwright installed.
fn chromium() -> Option<String> {
    xbabel_core::cdp::detect_chromium_binary()
        .map(str::to_string)
        .or_else(|| {
            let bundled = "/opt/pw-browsers/chromium";
            std::path::Path::new(bundled)
                .exists()
                .then(|| bundled.to_string())
        })
}

fn running_as_root() -> bool {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            status
                .lines()
                .find(|line| line.starts_with("Uid:"))
                .map(|line| line.split_whitespace().nth(1) == Some("0"))
        })
        .unwrap_or(false)
}

#[test]
fn a_pipe_tab_on_a_real_chromium_answers_calls_and_delivers_page_events() {
    use xbabel_core::ProcessSpawner;
    let Some(binary) = chromium() else {
        eprintln!("no Chromium installed: skipped");
        return;
    };
    let devtools = xbabel_core::cdp_pipe::reserve();
    let profile = std::env::temp_dir().join(format!(
        "xbabel-pipe-transport-{}-{devtools}",
        std::process::id()
    ));
    let mut args = vec![
        "--headless=new".to_string(),
        "--remote-debugging-pipe".to_string(),
        format!("--user-data-dir={}", profile.display()),
        "--no-first-run".to_string(),
    ];
    if running_as_root() {
        args.push("--no-sandbox".to_string());
    }
    args.push("data:text/html,<title>engine-tab</title>".to_string());
    let mut child = xbabel_core::OsProcessSpawner
        .spawn(&xbabel_core::ProcessCommand {
            program: binary,
            args,
            devtools: Some(devtools),
        })
        .expect("spawn");
    let target = xbabel_core::cdp::wait_for_page_target(devtools, Duration::from_secs(20))
        .expect("page target");
    let pipe = xbabel_core::cdp_pipe::lookup(devtools).expect("pipe");

    let runtime = runtime();
    let outcome = runtime.block_on(async {
        let (control, events) = open_tab(pipe, &target.id, true).await?;
        let mut events = events.expect("events");
        control.call("Runtime.enable", json!({})).await?;
        let sum = control.evaluate("40 + 2").await?;
        control.evaluate("console.log('xbabel-event')").await?;
        let mut logged = false;
        let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
        while let Ok(Some(event)) = tokio::time::timeout_at(deadline, events.recv()).await {
            if event.method == "Runtime.consoleAPICalled"
                && event.params.to_string().contains("xbabel-event")
            {
                logged = true;
                break;
            }
        }
        let missing = control.call("Nope.nothing", json!({})).await;
        session::Result::Ok((sum, logged, missing))
    });
    child.stop();

    let (sum, logged, missing) = outcome.expect("tab");
    assert_eq!(sum, json!(42));
    assert!(logged, "the console event never arrived");
    assert!(
        matches!(missing, Err(session::Error::Cdp(_))),
        "{missing:?}"
    );
}
