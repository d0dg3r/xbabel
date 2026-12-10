//! «Adressbuch verbinden» on a Google **Account**: consent, the new Google People
//! **AddressBookSource**, and the grant's permission record.

use super::*;
use xbabel_calendar::google::{GOOGLE_CALENDAR_SCOPE, GOOGLE_CONTACTS_SCOPE, GoogleCalendarInfo};
use xbabel_store::{InMemorySecretStore, SqliteHubStore};

/// A Hub with the in-memory keyring and one Google **Account** in the Work **Context**
/// whose grant records `scopes` (none: a grant stored before the record).
fn google_hub(scopes: &[&str]) -> (HubController, AccountId) {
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
            token_endpoint: None,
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
        vec![SourceConnectKind::GoogleContacts]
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
fn stored_grant(hub: &HubController, account_id: &AccountId) -> GoogleOAuthSecret {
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
