//! «Adressbuch verbinden» on a Google **Account**: consent, the new Google People
//! **AddressBookSource**, and the grant's permission record.

use super::*;
use xbabel_calendar::google::{GOOGLE_CALENDAR_SCOPE, GOOGLE_CONTACTS_SCOPE, GoogleCalendarInfo};
use xbabel_store::{InMemorySecretStore, SqliteHubStore};

/// A Hub with the in-memory keyring and one Google **Account** in the Work **Context**
/// whose grant records `scopes` (none: a grant stored before the record).
pub(super) fn google_hub(scopes: &[&str]) -> (HubController, AccountId) {
    google_hub_at(scopes, None)
}

/// Like [`google_hub`], with the grant refreshing at `token_endpoint`.
pub(super) fn google_hub_at(
    scopes: &[&str],
    token_endpoint: Option<String>,
) -> (HubController, AccountId) {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot");
    hub.add_google_calendar_sources(
        "Google Work".into(),
        Some("joe@work.example".into()),
        ContextKind::Work,
        &GoogleOAuthSecret {
            client_id: "gcal-client-id".into(),
            client_secret: Some("gcal-client-secret".into()),
            refresh_token: "1//calendar-refresh".into(),
            token_endpoint,
            granted_at_epoch_secs: Some(1_765_000_000),
            scopes: scopes.iter().map(|scope| scope.to_string()).collect(),
        },
        "https://www.googleapis.com/calendar/v3",
        vec![GoogleCalendarInfo {
            id: "primary".into(),
            summary: "Arbeit".into(),
            primary: true,
            writable: true,
            background_color: None,
        }],
    )
    .expect("google");
    let account_id = hub.config().accounts[0].id.clone();
    (hub, account_id)
}

#[test]
fn a_calendar_only_google_account_needs_consent_for_exactly_contacts() {
    let (hub, account_id) = google_hub(&[GOOGLE_CALENDAR_SCOPE]);
    let Some(SourceConnectStep::GoogleConsent(consent)) =
        hub.source_connect_step(&account_id, SourceConnectKind::GoogleContacts)
    else {
        panic!("consent needed");
    };
    assert_eq!(consent.scopes, vec![GOOGLE_CONTACTS_SCOPE.to_string()]);
}

#[test]
fn a_google_grant_stored_before_the_record_needs_consent_for_contacts() {
    let (hub, account_id) = google_hub(&[]);
    assert!(matches!(
        hub.source_connect_step(&account_id, SourceConnectKind::GoogleContacts),
        Some(SourceConnectStep::GoogleConsent(_))
    ));
}

#[test]
fn a_google_grant_that_covers_contacts_creates_the_source_now() {
    let (hub, account_id) = google_hub(&[GOOGLE_CALENDAR_SCOPE, GOOGLE_CONTACTS_SCOPE]);
    assert_eq!(
        hub.source_connect_step(&account_id, SourceConnectKind::GoogleContacts),
        Some(SourceConnectStep::CreateNow)
    );
}

#[test]
fn a_google_account_without_google_contacts_offers_them() {
    let (hub, account_id) = google_hub(&[]);
    assert_eq!(
        hub.source_connect_offers(&account_id),
        vec![SourceConnectKind::GoogleContacts, SourceConnectKind::Gmail]
    );
}

/// What the shell hands back after Google granted contacts on top of the calendar.
fn contacts_granted() -> Result<GoogleConsentGrant, String> {
    Ok(GoogleConsentGrant {
        refresh_token: "1//contacts-refresh".into(),
        scopes: vec![
            GOOGLE_CALENDAR_SCOPE.to_string(),
            GOOGLE_CONTACTS_SCOPE.to_string(),
        ],
        granted_at_epoch_secs: 1_765_100_000,
    })
}

/// The one Google People **AddressBookSource** of the **Account**.
fn google_people_source(hub: &HubController, account_id: &AccountId) -> AddressBookSourceConfig {
    let sources: Vec<_> = hub
        .config()
        .address_book_sources
        .iter()
        .filter(|source| &source.account_id == account_id)
        .cloned()
        .collect();
    assert_eq!(sources.len(), 1, "one AddressBookSource on the Account");
    sources[0].clone()
}

#[test]
fn a_successful_consent_creates_switched_on_google_contacts_in_the_account_context() {
    let (mut hub, account_id) = google_hub(&[GOOGLE_CALENDAR_SCOPE]);
    hub.resolve_interface_language("de");

    hub.finish_source_connect_consent(
        &account_id,
        SourceConnectKind::GoogleContacts,
        contacts_granted(),
    )
    .expect("connect");

    let source = google_people_source(&hub, &account_id);
    assert_eq!(source.kind, AddressBookSourceKind::GooglePeople);
    assert!(source.enabled);
    assert_eq!(source.context, ContextKind::Work);
    assert_eq!(source.name, "Google Kontakte");
}

#[test]
fn english_names_the_connected_source_google_contacts() {
    let (mut hub, account_id) = google_hub(&[GOOGLE_CALENDAR_SCOPE]);
    hub.resolve_interface_language("en");

    hub.finish_source_connect_consent(
        &account_id,
        SourceConnectKind::GoogleContacts,
        contacts_granted(),
    )
    .expect("connect");

    assert_eq!(
        google_people_source(&hub, &account_id).name,
        "Google contacts"
    );
}

/// The grant the in-memory keyring holds for the **Account**.
pub(super) fn stored_grant(hub: &HubController, account_id: &AccountId) -> GoogleOAuthSecret {
    let stored = hub
        .secrets()
        .get_secret(&google_secret_key(account_id))
        .expect("read")
        .expect("grant");
    serde_json::from_str(&stored).expect("grant json")
}

#[test]
fn a_successful_consent_stores_the_new_grant_with_its_permissions() {
    let (mut hub, account_id) = google_hub(&[GOOGLE_CALENDAR_SCOPE]);

    hub.finish_source_connect_consent(
        &account_id,
        SourceConnectKind::GoogleContacts,
        contacts_granted(),
    )
    .expect("connect");

    let grant = stored_grant(&hub, &account_id);
    assert_eq!(grant.refresh_token, "1//contacts-refresh");
    assert_eq!(grant.client_id, "gcal-client-id");
    assert_eq!(grant.granted_at_epoch_secs, Some(1_765_100_000));
    assert!(grant.covers(GOOGLE_CONTACTS_SCOPE));
}

/// A one-shot HTTP double on localhost that answers every request with `body`.
pub(super) fn serve_json(body: String) -> String {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut buf = [0u8; 8192];
        let _ = stream.read(&mut buf);
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(response.as_bytes());
    });
    format!("http://{addr}")
}

#[test]
fn connected_google_contacts_become_people_before_the_next_sync() {
    let token_endpoint = serve_json(
        serde_json::json!({ "access_token": "ya29.people", "expires_in": 3600 }).to_string(),
    );
    let (mut hub, account_id) = google_hub_at(
        &[GOOGLE_CALENDAR_SCOPE],
        Some(format!("{token_endpoint}/token")),
    );
    hub.finish_source_connect_consent(
        &account_id,
        SourceConnectKind::GoogleContacts,
        contacts_granted(),
    )
    .expect("connect");

    let mut start = hub.take_source_fetch(1_765_100_060).expect("fetch due");
    start.address_book_sources[0].url = serve_json(
        serde_json::json!({
            "connections": [{
                "names": [{ "displayName": "Ada" }],
                "emailAddresses": [{ "value": "ada@example.com" }]
            }]
        })
        .to_string(),
    );
    let fetched = xbabel_mail::fetch_person_mail(
        &start.address_book_sources,
        &start.mail_sources,
        hub.secrets_mut(),
        start.now_epoch_secs,
        None,
        None,
    );
    hub.apply_source_fetch(fetched);

    let names: Vec<_> = hub
        .personen_list()
        .into_iter()
        .map(|row| row.display_name)
        .collect();
    assert_eq!(names, vec!["Ada".to_string()]);
}

#[test]
fn a_cancelled_consent_leaves_the_configuration_and_the_grant_unchanged() {
    let (mut hub, account_id) = google_hub(&[GOOGLE_CALENDAR_SCOPE]);
    let config_before = hub.config().clone();
    let grant_before = stored_grant(&hub, &account_id);

    hub.finish_source_connect_consent(
        &account_id,
        SourceConnectKind::GoogleContacts,
        Err("Google OAuth abgebrochen oder fehlgeschlagen: access_denied".into()),
    )
    .expect("finish");

    assert_eq!(hub.config(), &config_before);
    assert_eq!(stored_grant(&hub, &account_id), grant_before);
}

#[test]
fn a_cancelled_consent_shows_on_the_account_card() {
    let (mut hub, account_id) = google_hub(&[GOOGLE_CALENDAR_SCOPE]);
    hub.resolve_interface_language("de");

    hub.finish_source_connect_consent(
        &account_id,
        SourceConnectKind::GoogleContacts,
        Err("access_denied".into()),
    )
    .expect("finish");

    assert_eq!(
        hub.settings_source_connect_status(&account_id).as_deref(),
        Some("Adressbuch nicht verbunden: access_denied")
    );
}

#[test]
fn a_consent_without_the_contacts_permission_creates_nothing_and_keeps_the_grant() {
    let (mut hub, account_id) = google_hub(&[GOOGLE_CALENDAR_SCOPE]);
    let grant_before = stored_grant(&hub, &account_id);

    hub.finish_source_connect_consent(
        &account_id,
        SourceConnectKind::GoogleContacts,
        Ok(GoogleConsentGrant {
            refresh_token: "1//calendar-only-again".into(),
            scopes: vec![GOOGLE_CALENDAR_SCOPE.to_string()],
            granted_at_epoch_secs: 1_765_100_000,
        }),
    )
    .expect("finish");

    assert!(hub.config().address_book_sources.is_empty());
    assert_eq!(stored_grant(&hub, &account_id), grant_before);
}

/// A Google **Account** that connected its contacts through a consent.
fn google_hub_with_contacts() -> (HubController, AccountId) {
    let (mut hub, account_id) = google_hub(&[GOOGLE_CALENDAR_SCOPE]);
    hub.finish_source_connect_consent(
        &account_id,
        SourceConnectKind::GoogleContacts,
        contacts_granted(),
    )
    .expect("connect");
    (hub, account_id)
}

#[test]
fn a_google_account_with_google_contacts_no_longer_offers_them() {
    let (hub, account_id) = google_hub_with_contacts();
    assert_eq!(
        hub.source_connect_offers(&account_id),
        vec![SourceConnectKind::Gmail]
    );
}

#[test]
fn removing_google_contacts_keeps_the_grant_and_its_permission_record() {
    let (mut hub, account_id) = google_hub_with_contacts();
    let source_id = google_people_source(&hub, &account_id).id;

    hub.arm_settings_source_removal(&source_id).expect("armed");
    hub.commit_settings_source_removal().expect("removed");

    assert!(stored_grant(&hub, &account_id).covers(GOOGLE_CONTACTS_SCOPE));
}

#[test]
fn connecting_google_contacts_again_after_removal_needs_no_consent() {
    let (mut hub, account_id) = google_hub_with_contacts();
    let source_id = google_people_source(&hub, &account_id).id;
    hub.arm_settings_source_removal(&source_id).expect("armed");
    hub.commit_settings_source_removal().expect("removed");

    assert_eq!(
        hub.source_connect_step(&account_id, SourceConnectKind::GoogleContacts),
        Some(SourceConnectStep::CreateNow)
    );
}

#[test]
fn removing_the_google_account_still_deletes_the_grant() {
    let (mut hub, account_id) = google_hub_with_contacts();

    hub.arm_settings_account_removal(&account_id)
        .expect("armed");
    hub.commit_settings_account_removal().expect("removed");

    assert_eq!(
        hub.secrets()
            .get_secret(&google_secret_key(&account_id))
            .expect("read"),
        None
    );
}

#[test]
fn a_successful_consent_after_a_cancelled_one_clears_the_card_line() {
    let (mut hub, account_id) = google_hub(&[GOOGLE_CALENDAR_SCOPE]);
    hub.finish_source_connect_consent(
        &account_id,
        SourceConnectKind::GoogleContacts,
        Err("access_denied".into()),
    )
    .expect("finish");

    hub.finish_source_connect_consent(
        &account_id,
        SourceConnectKind::GoogleContacts,
        contacts_granted(),
    )
    .expect("connect");

    assert_eq!(hub.settings_source_connect_status(&account_id), None);
}

#[test]
fn ui_settings_runs_the_consent_the_hub_asked_for_and_hands_the_grant_back() {
    let connect = include_str!("../ui_settings/source_connect.rs");
    let sign_in = include_str!("../ui_settings/google_sign_in.rs");
    let main = include_str!("../main.rs");
    for call in [
        "self.hub.settings_source_connect_status(account_id)",
        "self.start_google_browser_consent(",
        "view.finish_source_connect_consent(&account_id, kind, consent, cx)",
    ] {
        assert!(
            connect.contains(call),
            "ui_settings/source_connect.rs does not call {call}"
        );
    }
    assert!(sign_in.contains("pkce.consent_url(&client_id, &redirect_uri, scopes)"));
    assert!(sign_in.contains("let granted_scopes = tokens.granted_scopes();"));
    assert!(connect.contains("self.hub.source_connect_step(account_id, kind)"));
    assert!(connect.contains("self.start_source_connect_consent(account_id, kind, consent, cx)"));
    assert!(connect.contains(".finish_source_connect_consent(account_id, kind, consent);"));
    for moved in [
        "fn finish_source_connect_consent(",
        "fn land_source_connect(",
    ] {
        assert!(
            !main.contains(moved),
            "main.rs is frozen: {moved} moved out"
        );
    }
}

#[test]
fn reauthenticating_a_google_account_without_contacts_or_mail_asks_for_the_calendar_only() {
    let (hub, account_id) = google_hub(&[GOOGLE_CALENDAR_SCOPE, GOOGLE_CONTACTS_SCOPE]);
    assert_eq!(
        hub.settings_google_reauthentication_scopes(&account_id),
        vec![GOOGLE_CALENDAR_SCOPE.to_string()]
    );
}

/// Adds a Gmail **MailSource** to the **Account**, as ticket 03's connect would.
fn add_gmail_source(hub: &mut HubController, account_id: &AccountId) -> String {
    let source_id = format!("src-gmail-{}", account_id.0);
    hub.config.mail_sources.push(MailSourceConfig {
        id: source_id.clone(),
        account_id: account_id.clone(),
        kind: MailSourceKind::Gmail,
        context: ContextKind::Work,
        name: "Gmail".into(),
        enabled: true,
        url: String::new(),
        username: None,
        imap_port: None,
        invitation_calendar_id: None,
        invitation_scan: None,
        smtp_host: None,
    });
    source_id
}

#[test]
fn reauthenticating_a_google_account_with_contacts_and_gmail_asks_for_all_three_permissions() {
    let (mut hub, account_id) = google_hub_with_contacts();
    add_gmail_source(&mut hub, &account_id);
    assert_eq!(
        hub.settings_google_reauthentication_scopes(&account_id),
        vec![
            "https://www.googleapis.com/auth/calendar".to_string(),
            "https://www.googleapis.com/auth/contacts".to_string(),
            "https://www.googleapis.com/auth/gmail.readonly".to_string(),
        ]
    );
}

#[test]
fn reauthenticating_after_removing_gmail_no_longer_asks_for_the_gmail_permission() {
    let (mut hub, account_id) = google_hub_with_contacts();
    let gmail = add_gmail_source(&mut hub, &account_id);

    hub.arm_settings_source_removal(&gmail).expect("armed");
    hub.commit_settings_source_removal().expect("removed");

    assert_eq!(
        hub.settings_google_reauthentication_scopes(&account_id),
        vec![
            "https://www.googleapis.com/auth/calendar".to_string(),
            "https://www.googleapis.com/auth/contacts".to_string(),
        ]
    );
}

#[test]
fn a_new_reauthentication_grant_replaces_the_stored_grant_and_its_permission_record() {
    let (mut hub, account_id) = google_hub_with_contacts();
    add_gmail_source(&mut hub, &account_id);
    let granted = vec![
        "https://www.googleapis.com/auth/calendar".to_string(),
        "https://www.googleapis.com/auth/contacts".to_string(),
        "https://www.googleapis.com/auth/gmail.readonly".to_string(),
    ];

    hub.commit_settings_account_google_reauthentication(
        &account_id,
        "1//reauth-refresh",
        &granted,
        1_765_200_000,
    )
    .expect("commit");

    let grant = stored_grant(&hub, &account_id);
    assert_eq!(grant.refresh_token, "1//reauth-refresh");
    assert_eq!(grant.granted_at_epoch_secs, Some(1_765_200_000));
    assert_eq!(grant.scopes, granted);
}

#[test]
fn a_new_reauthentication_grant_keeps_the_configuration_of_the_existing_sources() {
    let (mut hub, account_id) = google_hub_with_contacts();
    add_gmail_source(&mut hub, &account_id);
    let config_before = hub.config().clone();

    hub.commit_settings_account_google_reauthentication(
        &account_id,
        "1//reauth-refresh",
        &hub.settings_google_reauthentication_scopes(&account_id),
        1_765_200_000,
    )
    .expect("commit");

    assert_eq!(hub.config(), &config_before);
}

#[test]
fn ui_settings_signs_a_google_account_in_again_with_the_permissions_the_hub_returned() {
    let accounts = include_str!("../ui_settings/accounts.rs");
    for call in [
        "self.hub.settings_google_reauthentication_scopes(account_id)",
        "self.start_google_browser_consent(client_id, client_secret, &scopes)",
        "&tokens.granted_scopes,",
    ] {
        assert!(
            accounts.contains(call),
            "ui_settings/accounts.rs does not call {call}"
        );
    }
}

#[test]
fn a_reauthentication_without_reported_permissions_keeps_the_permission_record() {
    let (mut hub, account_id) = google_hub(&[GOOGLE_CALENDAR_SCOPE, GOOGLE_CONTACTS_SCOPE]);

    hub.commit_settings_account_google_reauthentication(
        &account_id,
        "1//reauth-refresh",
        &[],
        1_765_200_000,
    )
    .expect("commit");

    assert_eq!(
        stored_grant(&hub, &account_id).scopes,
        vec![
            GOOGLE_CALENDAR_SCOPE.to_string(),
            GOOGLE_CONTACTS_SCOPE.to_string()
        ]
    );
}

#[test]
fn a_later_connect_that_creates_the_source_now_clears_the_failure_line() {
    let (mut hub, account_id) = google_hub(&[
        GOOGLE_CALENDAR_SCOPE,
        xbabel_calendar::google::GOOGLE_GMAIL_READONLY_SCOPE,
    ]);
    hub.finish_source_connect_consent(
        &account_id,
        SourceConnectKind::GoogleContacts,
        Err("access_denied".into()),
    )
    .expect("failed consent");

    hub.connect_account_source(&account_id, SourceConnectKind::Gmail)
        .expect("connect");

    assert_eq!(hub.settings_source_connect_status(&account_id), None);
}

#[test]
fn a_consent_whose_grant_vanished_meanwhile_shows_a_failure_line() {
    let (mut hub, account_id) = google_hub(&[GOOGLE_CALENDAR_SCOPE]);
    hub.resolve_interface_language("de");
    hub.forget_google_grants();

    hub.finish_source_connect_consent(
        &account_id,
        SourceConnectKind::GoogleContacts,
        contacts_granted(),
    )
    .expect("connect");

    assert_eq!(
        hub.settings_source_connect_status(&account_id).as_deref(),
        Some(
            "Adressbuch nicht verbunden: Die Google-Anmeldung dieses Kontos fehlt. Melde es erneut an."
        )
    );
}

#[test]
fn an_english_consent_whose_grant_vanished_meanwhile_shows_a_failure_line() {
    let (mut hub, account_id) = google_hub(&[GOOGLE_CALENDAR_SCOPE]);
    hub.resolve_interface_language("en");
    hub.forget_google_grants();

    hub.finish_source_connect_consent(
        &account_id,
        SourceConnectKind::GoogleContacts,
        contacts_granted(),
    )
    .expect("connect");

    assert_eq!(
        hub.settings_source_connect_status(&account_id).as_deref(),
        Some(
            "Address book not connected: This account's Google sign-in is missing. Sign it in again."
        )
    );
}
