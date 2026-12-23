//! Declining an Outlook **Invitation** goes to Graph `decline` (claims-match-code 05).

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use xbabel_calendar::outlook::{outlook_calendar_source_url, outlook_secret_key};
use xbabel_calendar::sync::decline_on_source;
use xbabel_core::{
    AccountId, CalendarSourceConfig, CalendarSourceKind, ContextKind, InMemorySecretStore,
    SecretStore,
};

#[test]
fn an_outlook_invitation_is_declined_over_graph() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind graph stand-in");
    let api_base = format!(
        "http://127.0.0.1:{}/v1.0/me",
        listener.local_addr().unwrap().port()
    );
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = [0u8; 8192];
        let n = stream.read(&mut buf).unwrap();
        let request = String::from_utf8_lossy(&buf[..n]).to_string();
        stream
            .write_all(b"HTTP/1.1 202 Accepted\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            .unwrap();
        request
    });
    let account = AccountId("teams-org".into());
    let source = CalendarSourceConfig {
        id: "src-outlook".into(),
        account_id: account.clone(),
        kind: CalendarSourceKind::OutlookTeams,
        context: ContextKind::Work,
        name: "Arbeit".into(),
        color_hex: "#0078D4".into(),
        enabled: true,
        writable: true,
        url: outlook_calendar_source_url(&api_base, "primary"),
        username: None,
    };
    let mut secrets = InMemorySecretStore::default();
    secrets
        .set_secret(&outlook_secret_key(&account), "graph-tok")
        .expect("token");
    let href = format!(
        "{}/events/aamk-evt-1",
        outlook_calendar_source_url(&api_base, "primary")
    );

    let removed = decline_on_source(&source, &secrets, &href).expect("declined");

    assert_eq!(removed, None, "Graph keeps the event and its answer");
    let request = server.join().unwrap();
    assert!(
        request.starts_with("POST ") && request.contains("/events/aamk-evt-1/decline"),
        "{request}"
    );
    assert!(request.contains("graph-tok"), "{request}");
}
