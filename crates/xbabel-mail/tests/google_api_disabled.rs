//! Google's «service disabled» refusal from the People and Gmail adapters (HTTP doubles).

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use serde_json::json;
use xbabel_core::{
    AccountId, AddressBookProvider, AddressBookSourceConfig, AddressBookSourceKind, ContextKind,
    MailProvider, MailSourceConfig, MailSourceKind,
};
use xbabel_mail::google::{
    GoogleApi, GoogleApiDisabled, GoogleGmailProvider, GooglePeopleProvider,
};

const PEOPLE_ACTIVATION: &str =
    "https://console.developers.google.com/apis/api/people.googleapis.com/overview?project=4711";
const GMAIL_ACTIVATION: &str =
    "https://console.developers.google.com/apis/api/gmail.googleapis.com/overview?project=4711";

/// One-shot HTTP double that answers every request with `status_line` and `body`.
fn serve(status_line: &'static str, body: String) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().unwrap();
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = [0u8; 8192];
        let _ = stream.read(&mut buf);
        let resp = format!(
            "HTTP/1.1 {status_line}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(resp.as_bytes());
    });
    format!("http://{addr}")
}

/// The body Google sends when the API is switched off in the user's Cloud project.
fn service_disabled_body(service: &str, activation_url: &str) -> String {
    json!({
        "error": {
            "code": 403,
            "message": format!("{service} has not been used in project 4711 before or it is disabled."),
            "status": "PERMISSION_DENIED",
            "details": [
                {
                    "@type": "type.googleapis.com/google.rpc.Help",
                    "links": [{ "description": "Google developers console API activation", "url": activation_url }]
                },
                {
                    "@type": "type.googleapis.com/google.rpc.ErrorInfo",
                    "reason": "SERVICE_DISABLED",
                    "domain": "googleapis.com",
                    "metadata": {
                        "consumer": "projects/4711",
                        "service": service,
                        "activationUrl": activation_url
                    }
                }
            ]
        }
    })
    .to_string()
}

fn people_source(url: String) -> AddressBookSourceConfig {
    AddressBookSourceConfig {
        id: "ab-google".into(),
        account_id: AccountId("personal".into()),
        kind: AddressBookSourceKind::GooglePeople,
        context: ContextKind::Personal,
        name: "People".into(),
        enabled: true,
        url,
        username: None,
    }
}

fn gmail_source(url: String) -> MailSourceConfig {
    MailSourceConfig {
        id: "mail-gmail".into(),
        account_id: AccountId("personal".into()),
        kind: MailSourceKind::Gmail,
        context: ContextKind::Personal,
        name: "Gmail".into(),
        enabled: true,
        url,
        username: None,
        imap_port: None,
        invitation_calendar_id: None,
        invitation_scan: None,
        smtp_host: None,
    }
}

#[test]
fn people_service_disabled_names_the_people_api_and_its_activation_link() {
    let base = serve(
        "403 Forbidden",
        service_disabled_body("people.googleapis.com", PEOPLE_ACTIVATION),
    );
    let source = people_source(base.clone());
    let provider = GooglePeopleProvider {
        source: &source,
        access_token: "tok",
        api_base: &base,
    };
    let err = provider.list_entries().expect_err("refused");
    assert_eq!(
        GoogleApiDisabled::from_message(&err.message),
        Some(GoogleApiDisabled {
            api: GoogleApi::People,
            activation_url: PEOPLE_ACTIVATION.into(),
        })
    );
}

#[test]
fn gmail_service_disabled_names_the_gmail_api_and_its_activation_link() {
    let base = serve(
        "403 Forbidden",
        service_disabled_body("gmail.googleapis.com", GMAIL_ACTIVATION),
    );
    let source = gmail_source(base.clone());
    let provider = GoogleGmailProvider {
        source: &source,
        access_token: "tok",
        api_base: &base,
    };
    let err = provider
        .list_messages(1_705_000_000, 1_705_320_000)
        .expect_err("refused");
    assert_eq!(
        GoogleApiDisabled::from_message(&err.message),
        Some(GoogleApiDisabled {
            api: GoogleApi::Gmail,
            activation_url: GMAIL_ACTIVATION.into(),
        })
    );
}

#[test]
fn people_403_for_another_reason_keeps_the_http_error() {
    let body = json!({
        "error": {
            "code": 403,
            "status": "PERMISSION_DENIED",
            "details": [{
                "@type": "type.googleapis.com/google.rpc.ErrorInfo",
                "reason": "ACCESS_TOKEN_SCOPE_INSUFFICIENT",
                "metadata": { "service": "people.googleapis.com" }
            }]
        }
    })
    .to_string();
    let base = serve("403 Forbidden", body.clone());
    let source = people_source(base.clone());
    let provider = GooglePeopleProvider {
        source: &source,
        access_token: "tok",
        api_base: &base,
    };
    let err = provider.list_entries().expect_err("refused");
    assert_eq!(err.message, format!("People HTTP 403: {body}"));
}

#[test]
fn gmail_server_error_keeps_the_http_error() {
    let base = serve("500 Internal Server Error", "boom".into());
    let source = gmail_source(base.clone());
    let provider = GoogleGmailProvider {
        source: &source,
        access_token: "tok",
        api_base: &base,
    };
    let err = provider
        .list_messages(1_705_000_000, 1_705_320_000)
        .expect_err("refused");
    assert_eq!(err.message, "Gmail list HTTP 500: boom");
}
