//! A Google People **AddressBookSource** reads with the **Account**'s stored Google grant:
//! the fetch exchanges the grant's refresh token for an access token first.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use serde_json::json;
use xbabel_core::{
    AccountId, AddressBookSourceConfig, AddressBookSourceKind, ContextKind, InMemorySecretStore,
    SecretStore,
};
use xbabel_mail::gmail_secret_key;
use xbabel_mail::sync::fetch_person_mail;

/// A one-shot HTTP double. It answers `body` only when the request carries `needle`.
fn serve_when(needle: &'static str, body: String) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut buf = [0u8; 8192];
        let n = stream.read(&mut buf).unwrap_or(0);
        let request = String::from_utf8_lossy(&buf[..n]).to_string();
        let (status, body) = if request.contains(needle) {
            ("200 OK", body)
        } else {
            ("401 Unauthorized", String::from("{}"))
        };
        let response = format!(
            "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(response.as_bytes());
    });
    format!("http://{addr}")
}

#[test]
fn google_people_reads_with_an_access_token_from_the_stored_grant() {
    let token_endpoint = serve_when(
        "refresh_token=1%2F%2Fcontacts-refresh",
        json!({ "access_token": "ya29.people", "expires_in": 3600, "token_type": "Bearer" })
            .to_string(),
    );
    let people_base = serve_when(
        "Bearer ya29.people",
        json!({
            "connections": [{
                "names": [{ "displayName": "Ada" }],
                "emailAddresses": [{ "value": "ada@example.com" }]
            }]
        })
        .to_string(),
    );
    let account = AccountId("google-1".into());
    let mut secrets = InMemorySecretStore::default();
    secrets
        .set_secret(
            &gmail_secret_key(&account),
            &json!({
                "client_id": "gcal-client-id",
                "client_secret": null,
                "refresh_token": "1//contacts-refresh",
                "token_endpoint": format!("{token_endpoint}/token"),
            })
            .to_string(),
        )
        .expect("grant");
    let source = AddressBookSourceConfig {
        id: "src-google-people".into(),
        account_id: account,
        kind: AddressBookSourceKind::GooglePeople,
        context: ContextKind::Work,
        name: "Google Kontakte".into(),
        enabled: true,
        url: people_base,
        username: None,
    };

    let fetched = fetch_person_mail(&[source], &[], &secrets, 0, None, None);

    assert_eq!(fetched.errors, vec![]);
    assert_eq!(fetched.address_books[0].entries[0].display_name, "Ada");
}
