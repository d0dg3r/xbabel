//! Seam: `xbabel-app --mcp` speaks Content-Length MCP without starting GPUI.

use serde_json::{Value, json};
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use tempfile::TempDir;

fn frame(body: &Value) -> Vec<u8> {
    let text = serde_json::to_string(body).expect("serialize");
    format!("Content-Length: {}\r\n\r\n{}", text.len(), text).into_bytes()
}

fn read_framed(stdout: &mut impl Read) -> Value {
    let mut headers = Vec::new();
    let mut buf = [0u8; 1];
    loop {
        stdout.read_exact(&mut buf).expect("header byte");
        headers.push(buf[0]);
        if headers.ends_with(b"\r\n\r\n") {
            break;
        }
        assert!(headers.len() < 4096, "headers too long");
    }
    let header_text = String::from_utf8(headers).expect("utf8 headers");
    let len = header_text
        .lines()
        .find_map(|line| {
            line.strip_prefix("Content-Length:")
                .or_else(|| line.strip_prefix("content-length:"))
        })
        .expect("Content-Length")
        .trim()
        .parse::<usize>()
        .expect("parse len");
    let mut body = vec![0u8; len];
    stdout.read_exact(&mut body).expect("body");
    serde_json::from_slice(&body).expect("json body")
}

fn xdg_home_with_babelfish(enabled: bool) -> TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    let config_dir = dir.path().join("xbabel");
    std::fs::create_dir_all(&config_dir).expect("config dir");
    let data_dir = dir.path().join("data");
    std::fs::create_dir_all(data_dir.join("xbabel")).expect("data dir");
    let enabled_lit = if enabled { "true" } else { "false" };
    let config = format!(
        r#"
default_jitsi_base_url = "https://meet.jit.si"

[work_quiet_hours]
enabled = true
active_start_hour = 8
active_end_hour = 18

[babelfish]
enabled = {enabled_lit}
"#
    );
    std::fs::write(config_dir.join("config.toml"), config).expect("write config");
    dir
}

#[test]
fn mcp_flag_lists_whitelist_tools_without_gpui() {
    let xdg = xdg_home_with_babelfish(true);
    let mut child = Command::new(env!("CARGO_BIN_EXE_xbabel-app"))
        .arg("--mcp")
        .env("XDG_CONFIG_HOME", xdg.path())
        .env("XDG_DATA_HOME", xdg.path().join("data"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn xbabel-app --mcp");

    let mut stdin = child.stdin.take().expect("stdin");
    let mut stdout = child.stdout.take().expect("stdout");

    let request = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/list",
        "params": {}
    });
    stdin.write_all(&frame(&request)).expect("write request");
    stdin.flush().expect("flush");
    drop(stdin);

    let reader = std::thread::spawn(move || read_framed(&mut stdout));
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(15) {
        if reader.is_finished() {
            break;
        }
        if let Ok(Some(status)) = child.try_wait() {
            let mut err = String::new();
            if let Some(mut e) = child.stderr.take() {
                let _ = e.read_to_string(&mut err);
            }
            panic!("--mcp exited early ({status}): {err}");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(
        reader.is_finished(),
        "--mcp did not answer tools/list within 15s (likely stuck in GPUI)"
    );

    let response = reader.join().expect("reader thread");
    let names: Vec<&str> = response["result"]["tools"]
        .as_array()
        .expect("tools array")
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();
    assert!(names.contains(&"create_draft"));
    assert!(names.contains(&"list_contexts"));
    assert!(
        names
            .iter()
            .all(|n| !n.contains("send") && *n != "place_call")
    );

    let status = child
        .wait_timeout(Duration::from_secs(5))
        .expect("wait")
        .unwrap_or_else(|| {
            let _ = child.kill();
            panic!("--mcp did not exit after stdin EOF");
        });
    assert!(status.success(), "--mcp should exit 0 after stdin EOF");
}

#[test]
fn mcp_flag_refuses_when_babelfish_disabled() {
    let xdg = xdg_home_with_babelfish(false);
    let output = Command::new(env!("CARGO_BIN_EXE_xbabel-app"))
        .arg("--mcp")
        .env("XDG_CONFIG_HOME", xdg.path())
        .env("XDG_DATA_HOME", xdg.path().join("data"))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("spawn xbabel-app --mcp");

    assert!(
        !output.status.success(),
        "--mcp must fail when Babelfish disabled"
    );
    let log = std::fs::read_to_string(
        xdg.path()
            .join("data")
            .join("xbabel")
            .join("diagnostics.log"),
    )
    .expect("diagnostics.log");
    let rest = log
        .lines()
        .next()
        .expect("diagnostic line")
        .split_once(' ')
        .expect("timestamp")
        .1;
    assert_eq!(rest, "error xbabel_app \"mcp failed\" code=mcp");
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(
        !err.contains("deaktiviert"),
        "raw failure was printed: {err}"
    );
}

trait WaitTimeout {
    fn wait_timeout(&mut self, dur: Duration) -> std::io::Result<Option<std::process::ExitStatus>>;
}

impl WaitTimeout for std::process::Child {
    fn wait_timeout(&mut self, dur: Duration) -> std::io::Result<Option<std::process::ExitStatus>> {
        let start = Instant::now();
        loop {
            if let Some(status) = self.try_wait()? {
                return Ok(Some(status));
            }
            if start.elapsed() >= dur {
                return Ok(None);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}
