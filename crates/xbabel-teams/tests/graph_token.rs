use std::process::Command;

fn read_token(storage_json: &str) -> String {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/src/graph_token.js");
    let harness = r#"
const fs = require("fs");
const entries = JSON.parse(process.argv[1]);
const localStorage = Object.create({
  getItem(key) { return Object.prototype.hasOwnProperty.call(entries, key) ? entries[key] : null; },
});
Object.assign(localStorage, entries);
global.localStorage = localStorage;
eval(fs.readFileSync(process.argv[2], "utf8"));
process.stdout.write(xbabelReadGraphToken());
"#;
    let output = Command::new("node")
        .arg("-e")
        .arg(harness)
        .arg(storage_json)
        .arg(script)
        .output()
        .expect("node");
    assert!(
        output.status.success(),
        "selector failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("utf8")
}

#[test]
fn graph_token_prefers_the_graph_jwt_and_skips_the_encrypted_cache() {
    let graph_jwt = "eyJhbGciOiJub25lIn0.eyJhdWQiOiJncmFwaCJ9.c2ln";
    let entries = serde_json::json!({
        "msal.accesstoken.encrypted": serde_json::json!({ "secret": "encrypted-cache-secret" }).to_string(),
        "msal.accesstoken.https://graph.microsoft.com/calendars.read": serde_json::json!({ "secret": graph_jwt, "target": "https://graph.microsoft.com" }).to_string(),
        "msal.accesstoken.teams": serde_json::json!({ "secret": "eyJhbGciOiJub25lIn0.eyJhdWQiOiJ0ZWFtcyJ9.c2ln" }).to_string(),
    });
    assert_eq!(read_token(&entries.to_string()), graph_jwt);

    let encrypted_only = serde_json::json!({
        "msal.accesstoken.https://graph.microsoft.com/calendars.read": serde_json::json!({ "secret": "encrypted-cache-secret", "target": "https://graph.microsoft.com" }).to_string(),
    });
    assert_eq!(read_token(&encrypted_only.to_string()), "");
}
