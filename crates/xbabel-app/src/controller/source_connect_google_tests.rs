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
