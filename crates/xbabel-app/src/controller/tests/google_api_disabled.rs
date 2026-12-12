//! A Google People **AddressBookSource** or Gmail **MailSource** whose API is switched off in
//! the user's Google Cloud project shows a sentence naming the API and its activation link
//! (connect-address-book-and-mail ticket 05).

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use super::*;
use xbabel_core::{
    AddressBookSourceConfig, AddressBookSourceKind, MailSourceConfig, MailSourceKind,
};
use xbabel_mail::google::gmail_secret_key;
use xbabel_store::InMemorySecretStore;

const NOW: i64 = 1_800_000_000;
const ACCOUNT: &str = "google-work";
const GMAIL_ACTIVATION: &str =
    "https://console.developers.google.com/apis/api/gmail.googleapis.com/overview?project=4711";
const PEOPLE_ACTIVATION: &str =
    "https://console.developers.google.com/apis/api/people.googleapis.com/overview?project=4711";

/// HTTP double: Google refuses one request because `service` is switched off.
fn google_refusing(service: &'static str, activation_url: &'static str) -> String {
    let body = serde_json::json!({
        "error": {
            "code": 403,
            "status": "PERMISSION_DENIED",
            "details": [{
                "@type": "type.googleapis.com/google.rpc.ErrorInfo",
                "reason": "SERVICE_DISABLED",
                "domain": "googleapis.com",
                "metadata": { "service": service, "activationUrl": activation_url }
            }]
        }
    })
    .to_string();
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().unwrap();
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = [0u8; 8192];
        let _ = stream.read(&mut buf);
        let resp = format!(
            "HTTP/1.1 403 Forbidden\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(resp.as_bytes());
    });
    format!("http://{addr}")
}

/// A Hub whose config holds `address_book_sources` and `mail_sources` on one Google
/// **Account**, with a bare access token in the in-memory keyring.
fn google_hub(
    language: &str,
    address_book_sources: Vec<AddressBookSourceConfig>,
    mail_sources: Vec<MailSourceConfig>,
) -> HubController {
    let mut secrets = InMemorySecretStore::default();
    secrets
        .set_secret(&gmail_secret_key(&AccountId(ACCOUNT.into())), "tok")
        .expect("secret");
    let config = HubConfig {
        address_book_sources,
        mail_sources,
        ..HubConfig::default()
    };
    let mut hub = HubController::boot_with_secrets(
        config,
        None,
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
        Box::new(secrets),
    )
    .expect("boot");
    hub.resolve_interface_language(language);
    hub
}

fn gmail_source(url: String) -> MailSourceConfig {
    MailSourceConfig {
        id: "mail-gmail".into(),
        account_id: AccountId(ACCOUNT.into()),
        kind: MailSourceKind::Gmail,
        context: ContextKind::Work,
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

fn people_source(url: String) -> AddressBookSourceConfig {
    AddressBookSourceConfig {
        id: "ab-google".into(),
        account_id: AccountId(ACCOUNT.into()),
        kind: AddressBookSourceKind::GooglePeople,
        context: ContextKind::Work,
        name: "Google Kontakte".into(),
        enabled: true,
        url,
        username: None,
    }
}

/// Runs the Hub's mail sync against the doubles; returns the shell's sync notice.
fn sync(hub: &mut HubController) -> Option<String> {
    let start = hub.begin_hub_sync(NOW).expect("sync starts");
    let fetched = xbabel_mail::fetch_person_mail(
        &start.address_book_sources,
        &start.mail_sources,
        hub.secrets_mut(),
        start.now_epoch_secs,
        None,
        None,
    );
    hub.apply_mail_sync(fetched, NOW)
}

#[test]
fn a_gmail_source_with_the_gmail_api_switched_off_names_it_in_german() {
    let base = google_refusing("gmail.googleapis.com", GMAIL_ACTIVATION);
    let mut hub = google_hub("de", Vec::new(), vec![gmail_source(base)]);
    sync(&mut hub);
    assert_eq!(
        hub.settings_mail_source_status("mail-gmail"),
        Some(format!(
            "Die Gmail API ist in deinem Google-Cloud-Projekt ausgeschaltet. Hier einschalten: {GMAIL_ACTIVATION}"
        ))
    );
}

#[test]
fn a_gmail_source_with_the_gmail_api_switched_off_names_it_in_english() {
    let base = google_refusing("gmail.googleapis.com", GMAIL_ACTIVATION);
    let mut hub = google_hub("en", Vec::new(), vec![gmail_source(base)]);
    sync(&mut hub);
    assert_eq!(
        hub.settings_mail_source_status("mail-gmail"),
        Some(format!(
            "The Gmail API is switched off in your Google Cloud project. Switch it on here: {GMAIL_ACTIVATION}"
        ))
    );
}

#[test]
fn a_google_people_source_with_the_people_api_switched_off_names_it_in_the_sync_notice() {
    let base = google_refusing("people.googleapis.com", PEOPLE_ACTIVATION);
    let mut hub = google_hub("de", vec![people_source(base)], Vec::new());
    assert_eq!(
        sync(&mut hub),
        Some(format!(
            "Mail-Sync: Die People API ist in deinem Google-Cloud-Projekt ausgeschaltet. Hier einschalten: {PEOPLE_ACTIVATION} (Google Kontakte)"
        ))
    );
}

#[test]
fn an_english_google_people_source_with_the_people_api_switched_off_names_it_in_the_sync_notice() {
    let base = google_refusing("people.googleapis.com", PEOPLE_ACTIVATION);
    let mut hub = google_hub("en", vec![people_source(base)], Vec::new());
    assert_eq!(
        sync(&mut hub),
        Some(format!(
            "Mail sync: The People API is switched off in your Google Cloud project. Switch it on here: {PEOPLE_ACTIVATION} (Google Kontakte)"
        ))
    );
}

#[test]
fn a_google_people_source_with_the_people_api_switched_off_names_it_under_its_row() {
    let base = google_refusing("people.googleapis.com", PEOPLE_ACTIVATION);
    let mut hub = google_hub("de", vec![people_source(base)], Vec::new());
    sync(&mut hub);
    assert_eq!(
        hub.settings_address_book_source_status("ab-google"),
        Some(format!(
            "Die People API ist in deinem Google-Cloud-Projekt ausgeschaltet. Hier einschalten: {PEOPLE_ACTIVATION}"
        ))
    );
}

#[test]
fn an_english_google_people_source_with_the_people_api_switched_off_names_it_under_its_row() {
    let base = google_refusing("people.googleapis.com", PEOPLE_ACTIVATION);
    let mut hub = google_hub("en", vec![people_source(base)], Vec::new());
    sync(&mut hub);
    assert_eq!(
        hub.settings_address_book_source_status("ab-google"),
        Some(format!(
            "The People API is switched off in your Google Cloud project. Switch it on here: {PEOPLE_ACTIVATION}"
        ))
    );
}

#[test]
fn ui_settings_draws_the_status_line_under_an_address_book_source_row() {
    let accounts = include_str!("../../ui_settings/accounts.rs");
    assert!(accounts.contains(".settings_address_book_source_status(&source.source_id)"));
}

#[test]
fn switching_on_the_api_of_a_refused_google_people_source_opens_its_activation_page() {
    let base = google_refusing("people.googleapis.com", PEOPLE_ACTIVATION);
    let mut hub = google_hub("de", vec![people_source(base)], Vec::new());
    sync(&mut hub);
    let opener = xbabel_core::RecordingUrlOpener::default();

    hub.open_settings_source_activation("ab-google", &opener)
        .expect("open");

    assert_eq!(opener.urls(), vec![PEOPLE_ACTIVATION.to_string()]);
}

#[test]
fn the_control_that_switches_the_api_on_reads_api_einschalten() {
    let mut hub = google_hub("de", Vec::new(), Vec::new());
    assert_eq!(hub.settings_source_activation_label(), "API einschalten");
    hub.resolve_interface_language("en");
    assert_eq!(hub.settings_source_activation_label(), "Switch the API on");
}

#[test]
fn ui_settings_draws_the_switch_on_control_on_a_refused_source_row() {
    let accounts = include_str!("../../ui_settings/accounts.rs");
    let connect = include_str!("../../ui_settings/source_connect.rs");
    assert_eq!(
        accounts.matches("self.render_source_activation(").count(),
        2,
        "mail and address book rows"
    );
    for call in [
        "self.hub.settings_source_activation_link(source_id)",
        "self.hub.settings_source_activation_label()",
        ".open_settings_source_activation(&source_id, &XdgUrlOpener)",
    ] {
        assert!(
            connect.contains(call),
            "ui_settings/source_connect.rs does not call {call}"
        );
    }
}
