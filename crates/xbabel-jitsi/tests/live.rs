//! Live interop: the Provider joins a local docker-jitsi-meet room next to a headless browser
//! **Participant**, audio arrives both ways, and the browser's camera decodes into a tile.
//! Not part of the quality gate.
//!
//! Needs a docker-jitsi-meet reachable at `JITSI_LIVE_URL` (default
//! `http://localhost:8000/xbabellive`, `PUBLIC_URL=http://localhost:8000` so `config.js` names a
//! `ws://` WebSocket), `node` >= 22 and `chromium` on `PATH`.
//!
//!   cargo test -p xbabel-jitsi --test live -- --ignored --nocapture

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use xbabel_core::{AccountId, CallEvent, CallProvider, CallState, VideoKey};
use xbabel_jitsi::{AudioMode, JitsiCallProvider, JitsiJoinOptions, JitsiPorts};

/// The browser's `audioLevel` for our 0.3-amplitude tone is far above this.
const HEARD_LEVEL: f64 = 0.05;
const HEARD_PACKETS: u64 = 100;

fn browser_heard_us(lines: &[String]) -> bool {
    lines.iter().any(|line| {
        line.split("in audio")
            .skip(1)
            .filter_map(|rest| rest.split("level=").nth(1))
            .filter_map(|v| v.split(|c: char| c != '.' && !c.is_ascii_digit()).next())
            .filter_map(|v| v.parse::<f64>().ok())
            .any(|level| level >= HEARD_LEVEL)
    })
}

#[test]
#[ignore = "needs a local docker-jitsi-meet, node and chromium"]
fn live_guest_join_carries_audio_both_ways_and_decodes_the_browser_camera() {
    let url = std::env::var("JITSI_LIVE_URL")
        .unwrap_or_else(|_| "http://localhost:8000/xbabellive".into());
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/live/browser.mjs");
    let mut browser = Command::new("node")
        .args([script, &url, "60"])
        .stdout(Stdio::piped())
        .spawn()
        .expect("node browser.mjs");
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink = seen.clone();
    let stdout = browser.stdout.take().unwrap();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            println!("{line}");
            sink.lock().unwrap().push(line);
        }
    });
    std::thread::sleep(Duration::from_secs(8));

    let rt = tokio::runtime::Runtime::new().unwrap();
    let mut provider = JitsiCallProvider::start(
        AccountId("jitsi-live".into()),
        rt.handle(),
        JitsiPorts::live(),
        JitsiJoinOptions {
            display_name: "xbabel live".into(),
            audio: AudioMode::Tone,
            focus_retry: Duration::from_secs(2),
            connect_timeout: Duration::from_secs(15),
        },
    );
    provider.join_meeting(&url).unwrap();

    let start = Instant::now();
    let (mut we_heard, mut they_heard) = (false, false);
    // Endpoint ids of the browser **Participant** tiles, and those whose camera decoded.
    let (mut tiles, mut decoded) = (Vec::<String>::new(), Vec::<String>::new());
    let seen_video =
        |tiles: &[String], decoded: &[String]| decoded.iter().any(|d| tiles.contains(d));
    while start.elapsed() < Duration::from_secs(45)
        && !(we_heard && they_heard && seen_video(&tiles, &decoded))
    {
        for event in provider.drain_call_events() {
            match &event {
                CallEvent::Media(surface) => {
                    tiles = surface
                        .tiles
                        .iter()
                        .map(|t| t.participant.id.clone())
                        .collect();
                }
                CallEvent::VideoReady(frames) => {
                    for (key, picture) in frames {
                        if let VideoKey::Participant(id) = key
                            && picture.width > 0
                            && !decoded.contains(id)
                        {
                            decoded.push(id.clone());
                        }
                    }
                    continue;
                }
                _ => {}
            }
            println!("[provider] {event:?}");
            assert!(!matches!(event, CallEvent::Failed(_)), "{event:?}");
        }
        we_heard = provider.received_audio_packets() >= HEARD_PACKETS;
        they_heard = browser_heard_us(&seen.lock().unwrap());
        std::thread::sleep(Duration::from_millis(500));
    }
    provider.hangup().unwrap();
    // The script ends on its own clock and removes its Chromium profile.
    let _ = browser.wait();

    assert_eq!(provider.call_state(), Some(CallState::Ended));
    assert!(we_heard, "no remote audio reached the Provider");
    assert!(
        they_heard,
        "the browser Participant never heard the Provider"
    );
    assert!(
        provider.decoded_video_frames() > 0,
        "no video frame of the browser camera decoded"
    );
    assert!(
        seen_video(&tiles, &decoded),
        "no decoded picture reached a Participant tile: tiles {tiles:?}, video {decoded:?}"
    );
}
