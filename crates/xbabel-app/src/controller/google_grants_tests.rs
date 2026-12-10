//! The grant of a Google **Account** answers Settings and the connect step from memory.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;
use xbabel_calendar::google::{GOOGLE_CALENDAR_SCOPE, GoogleCalendarInfo};
use xbabel_store::{InMemorySecretStore, SqliteHubStore};

/// The in-memory keyring that counts its reads.
#[derive(Default)]
struct CountingSecrets {
    inner: InMemorySecretStore,
    reads: Arc<AtomicUsize>,
}

impl SecretStore for CountingSecrets {
    fn get_secret(&self, key: &str) -> Result<Option<String>, ProviderError> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        self.inner.get_secret(key)
    }

    fn set_secret(&mut self, key: &str, value: &str) -> Result<(), ProviderError> {
        self.inner.set_secret(key, value)
    }

    fn delete_secret(&mut self, key: &str) -> Result<(), ProviderError> {
        self.inner.delete_secret(key)
    }
}

/// A calendar-only Google **Account** connected in this run; the keyring counts its reads.
fn counted_google_hub() -> (HubController, AccountId, Arc<AtomicUsize>) {
    let secrets = CountingSecrets::default();
    let reads = secrets.reads.clone();
    let mut hub = HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
        Box::new(secrets),
    )
    .expect("boot");
    hub.add_google_calendar_sources(
        "Google Work".into(),
        Some("joe@work.example".into()),
        ContextKind::Work,
        &calendar_grant(),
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
    (hub, account_id, reads)
}

fn calendar_grant() -> GoogleOAuthSecret {
    GoogleOAuthSecret {
        client_id: "gcal-client-id".into(),
        client_secret: Some("gcal-client-secret".into()),
        refresh_token: "1//calendar-refresh".into(),
        token_endpoint: None,
        granted_at_epoch_secs: Some(1_765_000_000),
        scopes: vec![GOOGLE_CALENDAR_SCOPE.to_string()],
    }
}

#[test]
fn the_connect_offers_and_step_of_a_google_account_read_no_keyring() {
    let (hub, account_id, reads) = counted_google_hub();
    let before = reads.load(Ordering::SeqCst);

    let offers = hub.source_connect_offers(&account_id);
    let step = hub.source_connect_step(&account_id, SourceConnectKind::GoogleContacts);

    assert_eq!(offers.len(), 2, "contacts and Gmail are offered");
    assert!(matches!(step, Some(SourceConnectStep::GoogleConsent(_))));
    assert_eq!(reads.load(Ordering::SeqCst), before, "no keyring read");
}

/// The keyring of an earlier run, holding the calendar-only grant of `account_id`.
fn keyring_of_an_earlier_run(account_id: &AccountId) -> InMemorySecretStore {
    let mut secrets = InMemorySecretStore::default();
    let grant = serde_json::to_string(&calendar_grant()).expect("grant");
    secrets
        .set_secret(&google_secret_key(account_id), &grant)
        .expect("secret");
    secrets
}

/// A Hub started with the config of an earlier run that connected one Google **Account**.
fn restarted_google_hub() -> (HubController, AccountId) {
    let (earlier, account_id, _) = counted_google_hub();
    let hub = HubController::boot_with_secrets(
        earlier.config().clone(),
        None,
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
        Box::new(keyring_of_an_earlier_run(&account_id)),
    )
    .expect("boot");
    (hub, account_id)
}

#[test]
fn a_google_grant_from_an_earlier_run_is_offered_once_the_background_read_landed() {
    let (mut hub, account_id) = restarted_google_hub();
    assert_eq!(hub.source_connect_offers(&account_id), Vec::new());

    let read = hub.begin_google_grant_read().expect("a read starts");
    let grants = read_google_grants(&keyring_of_an_earlier_run(&account_id), &read);
    hub.apply_google_grant_read(read, grants);

    assert_eq!(
        hub.source_connect_offers(&account_id),
        vec![SourceConnectKind::GoogleContacts, SourceConnectKind::Gmail]
    );
}

#[test]
fn the_tick_reads_the_google_grants_on_the_background_executor() {
    let tick = include_str!("../hub_tick.rs");
    let connect = include_str!("../ui_settings/source_connect.rs");
    assert!(tick.contains("self.start_google_grant_read(cx);"));
    let start = connect
        .split("fn start_google_grant_read(")
        .nth(1)
        .expect("ui_settings/source_connect.rs starts the read");
    for call in [
        "self.hub.begin_google_grant_read()",
        ".background_executor()",
        "read_google_grants(&OsKeyringSecretStore, &read)",
        "view.hub.apply_google_grant_read(read, grants)",
    ] {
        assert!(
            start.contains(call),
            "start_google_grant_read does not call {call}"
        );
    }
}

#[test]
fn finishing_a_google_consent_reads_no_keyring() {
    let (mut hub, account_id, reads) = counted_google_hub();
    let before = reads.load(Ordering::SeqCst);

    let connected = hub
        .finish_source_connect_consent(
            &account_id,
            SourceConnectKind::GoogleContacts,
            Ok(GoogleConsentGrant {
                refresh_token: "1//contacts-refresh".into(),
                scopes: vec![xbabel_calendar::google::GOOGLE_CONTACTS_SCOPE.to_string()],
                granted_at_epoch_secs: 1_765_100_000,
            }),
        )
        .expect("connect");

    assert!(connected.is_some(), "the source is created");
    assert_eq!(reads.load(Ordering::SeqCst), before, "no keyring read");
}
