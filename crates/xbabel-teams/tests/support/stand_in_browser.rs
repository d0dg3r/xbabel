//! A stand-in Chromium on a registered DevTools pipe with one Teams page target. `Target.*`
//! is answered here; every page command goes to `answer(method, params)`, whose value is
//! the command's `result`.

use std::io::{BufRead, BufReader, Write};

use serde_json::{Value, json};

pub fn stand_in_browser(mut answer: impl FnMut(&str, &Value) -> Value + Send + 'static) -> u16 {
    let (browser_reads, hub_writes) = std::io::pipe().expect("pipe");
    let (hub_reads, mut browser_writes) = std::io::pipe().expect("pipe");
    std::thread::spawn(move || {
        let mut reader = BufReader::new(browser_reads);
        let mut frame = Vec::new();
        while reader.read_until(0, &mut frame).unwrap_or(0) > 0 {
            frame.pop();
            let command: Value = serde_json::from_slice(&frame).expect("json");
            frame.clear();
            let method = command["method"].as_str().unwrap_or_default();
            let result = match method {
                "Target.getTargets" => json!({"targetInfos": [{
                    "targetId": "teams-page-1",
                    "type": "page",
                    "title": "Chat | Microsoft Teams",
                    "url": "https://teams.cloud.microsoft/"
                }]}),
                "Target.attachToTarget" => json!({"sessionId": "S-teams-page-1"}),
                "Target.detachFromTarget" => json!({}),
                _ => answer(method, &command["params"]),
            };
            let mut bytes =
                serde_json::to_vec(&json!({"id": command["id"], "result": result})).expect("bytes");
            bytes.push(0);
            if browser_writes.write_all(&bytes).is_err() {
                break;
            }
        }
    });
    let devtools = xbabel_core::cdp_pipe::reserve();
    xbabel_core::cdp_pipe::register(
        devtools,
        xbabel_core::cdp_pipe::CdpPipe::new(hub_writes, hub_reads),
    );
    devtools
}
