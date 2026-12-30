//! Read-only: the Personal CSA `chats` rows as JSON lines to $DUMP_PATH.
//! Personal needs `SessionConfig::for_personal()`; `Session::connect` alone panics on the first page fetch.
//! Used by `scripts/dev/teams-list-parity.sh`; see `docs/agents/teams-live-probes.md`.
use chatsvc::personal::{PersonalCookieTransport, fetch_updates};
use session::{DEFAULT_ENDPOINT, Session, SessionConfig};
use std::io::Write;

#[tokio::main]
async fn main() {
    let endpoint = std::env::var("CDP_ENDPOINT").unwrap_or_else(|_| DEFAULT_ENDPOINT.to_owned());
    let path = std::env::var("DUMP_PATH").expect("DUMP_PATH");
    let session = Session::connect_with(&endpoint, SessionConfig::for_personal())
        .await
        .expect("browser");
    let updates = fetch_updates(&PersonalCookieTransport::new(&session), None)
        .await
        .expect("updates");
    let mut out = std::fs::File::create(&path).expect("dump file");
    let rows = updates["chats"].as_array().cloned().unwrap_or_default();
    for row in &rows {
        writeln!(out, "{row}").expect("write");
    }
    println!("{} personal row(s) -> {path}", rows.len());
}
