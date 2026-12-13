//! DevTools over Chromium's fd 3/4 pipes (cdp-pipe 01, audit B1).

use std::io::{BufRead, BufReader, Write};
use std::sync::mpsc;
use std::time::Duration;

use serde_json::{Value, json};
use xbabel_core::cdp_pipe::CdpPipe;

/// A stand-in browser on two OS pipes: answers each command with `answer(command)`, after
/// sending the `events` that `before(command)` returns.
fn stand_in(answer: impl Fn(&Value) -> Option<Value> + Send + 'static) -> std::sync::Arc<CdpPipe> {
    let (browser_reads, hub_writes) = std::io::pipe().expect("pipe");
    let (hub_reads, mut browser_writes) = std::io::pipe().expect("pipe");
    std::thread::spawn(move || {
        let mut reader = BufReader::new(browser_reads);
        let mut frame = Vec::new();
        while reader.read_until(0, &mut frame).unwrap_or(0) > 0 {
            frame.pop();
            let command: Value = serde_json::from_slice(&frame).expect("json");
            frame.clear();
            if let Some(reply) = answer(&command) {
                let mut bytes = serde_json::to_vec(&reply).expect("bytes");
                bytes.push(0);
                if browser_writes.write_all(&bytes).is_err() {
                    break;
                }
            }
        }
    });
    CdpPipe::new(hub_writes, hub_reads)
}

#[test]
fn a_call_gets_the_answer_with_its_id() {
    let pipe = stand_in(|command| {
        Some(json!({"id": command["id"], "result": {"echo": command["method"]}}))
    });

    let answer = pipe
        .call(None, "Target.getTargets", json!({}), Duration::from_secs(2))
        .expect("answer");

    assert_eq!(answer, json!({"echo": "Target.getTargets"}));
}

#[test]
fn an_error_answer_becomes_an_error() {
    let pipe = stand_in(|command| {
        Some(json!({"id": command["id"], "error": {"code": -32601, "message": "no such method"}}))
    });

    let err = pipe
        .call(
            Some("S1"),
            "Nope.nothing",
            json!({}),
            Duration::from_secs(2),
        )
        .expect_err("error");

    assert!(err.to_string().contains("no such method"), "{err}");
}

#[test]
fn a_command_on_a_session_carries_its_session_id() {
    let pipe = stand_in(|command| {
        Some(json!({"id": command["id"], "result": {"session": command["sessionId"]}}))
    });

    let answer = pipe
        .call(
            Some("S7"),
            "Runtime.evaluate",
            json!({}),
            Duration::from_secs(2),
        )
        .expect("answer");

    assert_eq!(answer, json!({"session": "S7"}));
}

#[test]
fn events_reach_the_subscriber_of_their_session() {
    let (browser_reads, hub_writes) = std::io::pipe().expect("pipe");
    let (hub_reads, mut browser_writes) = std::io::pipe().expect("pipe");
    let pipe = CdpPipe::new(hub_writes, hub_reads);
    let (seen_tx, seen) = mpsc::channel();
    pipe.subscribe(
        "S1",
        Box::new(move |method: &str, params: &Value| {
            seen_tx.send((method.to_string(), params.clone())).is_ok()
        }),
    );

    for frame in [
        json!({"sessionId": "S2", "method": "Runtime.consoleAPICalled", "params": {"n": 2}}),
        json!({"sessionId": "S1", "method": "Runtime.consoleAPICalled", "params": {"n": 1}}),
    ] {
        let mut bytes = serde_json::to_vec(&frame).expect("bytes");
        bytes.push(0);
        browser_writes.write_all(&bytes).expect("write");
    }

    let got = seen.recv_timeout(Duration::from_secs(2)).expect("event");
    assert_eq!(
        got,
        ("Runtime.consoleAPICalled".to_string(), json!({"n": 1}))
    );
    assert!(seen.recv_timeout(Duration::from_millis(100)).is_err());
    drop(browser_reads);
}

#[test]
fn a_waiting_call_fails_at_once_when_the_browser_goes_away() {
    let (browser_reads, hub_writes) = std::io::pipe().expect("pipe");
    let (hub_reads, browser_writes) = std::io::pipe().expect("pipe");
    let pipe = CdpPipe::new(hub_writes, hub_reads);
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(100));
        drop(browser_writes);
        drop(browser_reads);
    });

    let started = std::time::Instant::now();
    let err = pipe
        .call(
            None,
            "Target.getTargets",
            json!({}),
            Duration::from_secs(10),
        )
        .expect_err("gone");

    assert!(
        started.elapsed() < Duration::from_secs(5),
        "waited for the timeout: {err}"
    );
    assert!(pipe.is_closed());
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

fn start_chromium(binary: String, page: &str) -> (Box<dyn xbabel_core::ManagedProcess>, u16) {
    use xbabel_core::ProcessSpawner;
    let profile = std::env::temp_dir().join(format!(
        "xbabel-cdp-pipe-{}-{}",
        std::process::id(),
        xbabel_core::cdp_pipe::reserve()
    ));
    let devtools = xbabel_core::cdp_pipe::reserve();
    let mut args = vec![
        "--headless=new".to_string(),
        "--remote-debugging-pipe".to_string(),
        format!("--user-data-dir={}", profile.display()),
        "--no-first-run".to_string(),
        "--no-default-browser-check".to_string(),
    ];
    // Containers run tests as root, where Chromium refuses its sandbox.
    if running_as_root() {
        args.push("--no-sandbox".to_string());
    }
    args.push(page.to_string());
    let child = xbabel_core::OsProcessSpawner
        .spawn(&xbabel_core::ProcessCommand {
            program: binary,
            args,
            devtools: Some(devtools),
        })
        .expect("spawn chromium");
    (child, devtools)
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
fn a_real_chromium_on_the_pipe_lists_evaluates_and_navigates_its_page() {
    let Some(binary) = chromium() else {
        eprintln!("no Chromium installed: skipped");
        return;
    };
    let (mut child, devtools) = start_chromium(binary, "data:text/html,<title>xbabel-one</title>");

    let target = xbabel_core::cdp::wait_for_page_target(devtools, Duration::from_secs(20))
        .expect("page target");
    let mut title = Value::Null;
    for _ in 0..50 {
        title = xbabel_core::cdp::send_cdp_command(
            &target.web_socket_debugger_url,
            1,
            "Runtime.evaluate",
            json!({"expression": "document.title", "returnByValue": true}),
        )
        .expect("evaluate")["result"]["result"]["value"]
            .clone();
        if title == "xbabel-one" {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(title, "xbabel-one");

    xbabel_core::cdp::cdp_navigate(
        &target.web_socket_debugger_url,
        "data:text/html,<title>xbabel-two</title>",
    )
    .expect("navigate");
    let mut seen = String::new();
    for _ in 0..50 {
        let targets = xbabel_core::cdp::query_page_targets(devtools).expect("targets");
        seen = targets.first().map(|t| t.title.clone()).unwrap_or_default();
        if seen == "xbabel-two" {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(seen, "xbabel-two");

    child.stop();
}
