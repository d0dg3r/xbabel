//! «Mail verbinden» on a Google **Account**: consent for Gmail read-only, the new Gmail
//! **MailSource**, and the grant's permission record.

use super::google_tests::google_hub;
use super::*;
use xbabel_calendar::google::{GOOGLE_CALENDAR_SCOPE, GOOGLE_GMAIL_READONLY_SCOPE};

#[test]
fn a_calendar_only_google_account_needs_consent_for_exactly_gmail_readonly() {
    let (hub, account_id) = google_hub(&[GOOGLE_CALENDAR_SCOPE]);
    let Some(SourceConnectStep::GoogleConsent(consent)) =
        hub.source_connect_step(&account_id, SourceConnectKind::Gmail)
    else {
        panic!("consent needed");
    };
    assert_eq!(consent.scopes, vec![GOOGLE_GMAIL_READONLY_SCOPE.to_string()]);
}

#[test]
fn a_google_grant_that_covers_gmail_readonly_creates_the_source_now() {
    let (hub, account_id) = google_hub(&[GOOGLE_CALENDAR_SCOPE, GOOGLE_GMAIL_READONLY_SCOPE]);
    assert_eq!(
        hub.source_connect_step(&account_id, SourceConnectKind::Gmail),
        Some(SourceConnectStep::CreateNow)
    );
}

#[test]
fn a_google_account_without_gmail_offers_it() {
    let (hub, account_id) = google_hub(&[GOOGLE_CALENDAR_SCOPE]);
    assert!(
        hub.source_connect_offers(&account_id)
            .contains(&SourceConnectKind::Gmail)
    );
}

/// What the shell hands back after Google granted Gmail read-only on top of the calendar.
fn gmail_granted() -> Result<GoogleConsentGrant, String> {
    Ok(GoogleConsentGrant {
        refresh_token: "1//gmail-refresh".into(),
        scopes: vec![
            GOOGLE_CALENDAR_SCOPE.to_string(),
            GOOGLE_GMAIL_READONLY_SCOPE.to_string(),
        ],
        granted_at_epoch_secs: 1_765_100_000,
    })
}

/// The one Gmail **MailSource** of the **Account**.
fn gmail_source(hub: &HubController, account_id: &AccountId) -> MailSourceConfig {
    let sources: Vec<_> = hub
        .config()
        .mail_sources
        .iter()
        .filter(|source| &source.account_id == account_id && source.kind == MailSourceKind::Gmail)
        .cloned()
        .collect();
    assert_eq!(sources.len(), 1, "one Gmail MailSource on the Account");
    sources[0].clone()
}

#[test]
fn a_successful_consent_creates_switched_on_gmail_in_the_account_context() {
    let (mut hub, account_id) = google_hub(&[GOOGLE_CALENDAR_SCOPE]);
    hub.resolve_interface_language("de");

    hub.finish_source_connect_consent(&account_id, SourceConnectKind::Gmail, gmail_granted())
        .expect("connect");

    let source = gmail_source(&hub, &account_id);
    assert!(source.enabled);
    assert_eq!(source.context, ContextKind::Work);
    assert_eq!(source.name, "Gmail");
}

#[test]
fn english_names_the_connected_mail_source_gmail() {
    let (mut hub, account_id) = google_hub(&[GOOGLE_CALENDAR_SCOPE]);
    hub.resolve_interface_language("en");

    hub.finish_source_connect_consent(&account_id, SourceConnectKind::Gmail, gmail_granted())
        .expect("connect");

    assert_eq!(gmail_source(&hub, &account_id).name, "Gmail");
}
