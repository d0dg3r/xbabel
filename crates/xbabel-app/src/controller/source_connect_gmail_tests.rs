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
