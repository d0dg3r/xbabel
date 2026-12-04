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
    let fresh_expires = (std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_secs()
        + 3_600)
        .to_string();
    let entries = serde_json::json!({
        "msal.accesstoken.encrypted": serde_json::json!({ "secret": "encrypted-cache-secret" }).to_string(),
        "msal.accesstoken.https://graph.microsoft.com/calendars.read": serde_json::json!({
            "secret": graph_jwt,
            "target": "https://graph.microsoft.com/Calendars.Read https://graph.microsoft.com/User.Read",
            "expiresOn": fresh_expires,
        }).to_string(),
        "msal.accesstoken.teams": serde_json::json!({ "secret": "eyJhbGciOiJub25lIn0.eyJhdWQiOiJ0ZWFtcyJ9.c2ln" }).to_string(),
    });
    assert_eq!(read_token(&entries.to_string()), graph_jwt);

    let encrypted_only = serde_json::json!({
        "msal.accesstoken.https://graph.microsoft.com/calendars.read": serde_json::json!({ "secret": "encrypted-cache-secret", "target": "https://graph.microsoft.com" }).to_string(),
    });
    assert_eq!(read_token(&encrypted_only.to_string()), "");
}

#[test]
fn graph_token_discards_an_expired_graph_jwt() {
    let expired_jwt = "eyJhbGciOiJub25lIn0.eyJhdWQiOiJncmFwaCJ9.ZXhwaXJlZA";
    let entries = serde_json::json!({
        "msal.accesstoken.https://graph.microsoft.com/calendars.read": serde_json::json!({
            "secret": expired_jwt,
            "target": "https://graph.microsoft.com/Calendars.Read",
            "expiresOn": "1000",
        }).to_string(),
    });
    assert_eq!(read_token(&entries.to_string()), "");
}

#[test]
fn graph_token_skips_a_files_only_graph_jwt() {
    let files_jwt = "eyJhbGciOiJub25lIn0.eyJhdWQiOiJmaWxlcyJ9.c2ln";
    let fresh_expires = (std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_secs()
        + 3_600)
        .to_string();
    let entries = serde_json::json!({
        "msal.accesstoken.https://graph.microsoft.com/files.readwrite": serde_json::json!({
            "secret": files_jwt,
            "target": "https://graph.microsoft.com/Files.ReadWrite",
            "expiresOn": fresh_expires,
        }).to_string(),
    });
    assert_eq!(read_token(&entries.to_string()), "");
}

fn acquire_token(storage_json: &str) -> String {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/src/graph_token.js");
    let harness = r#"
const fs = require("fs");
const entries = JSON.parse(process.argv[1]);
const localStorage = Object.create({
  getItem(key) { return Object.prototype.hasOwnProperty.call(entries, key) ? entries[key] : null; },
  key(i) { return Object.keys(entries)[i] || null; },
  get length() { return Object.keys(entries).length; },
});
Object.assign(localStorage, entries);
global.localStorage = localStorage;
global.fetch = async (_url, _opts) => ({
  ok: true,
  async json() {
    return {
      access_token: "eyJhbGciOiJub25lIn0.eyJhdWQiOiJncmFwaC1yZWZyZXNoZWQifQ.c2ln",
      scope: "https://graph.microsoft.com/Calendars.Read",
      expires_in: 3600,
    };
  },
});
eval(fs.readFileSync(process.argv[2], "utf8"));
xbabelAcquireGraphToken().then((token) => process.stdout.write(token || ""));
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
        "acquire failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("utf8")
}

#[test]
fn graph_token_acquires_a_fresh_graph_jwt_from_a_refresh_token() {
    let entries = serde_json::json!({
        "msal.refreshtoken.1": serde_json::json!({
            "credentialType": "RefreshToken",
            "secret": "refresh-secret",
            "clientId": "teams-client",
            "homeAccountId": "uid.tenant",
            "realm": "tenant",
        }).to_string(),
        "msal.accesstoken.https://graph.microsoft.com/calendars.read": serde_json::json!({
            "secret": "eyJhbGciOiJub25lIn0.eyJhdWQiOiJncmFwaCJ9.ZXhwaXJlZA",
            "target": "https://graph.microsoft.com",
            "expiresOn": "1000",
            "credentialType": "AccessToken",
            "homeAccountId": "uid.tenant",
            "realm": "tenant",
            "clientId": "teams-client",
        }).to_string(),
    });
    assert_eq!(
        acquire_token(&entries.to_string()),
        "eyJhbGciOiJub25lIn0.eyJhdWQiOiJncmFwaC1yZWZyZXNoZWQifQ.c2ln"
    );
}
