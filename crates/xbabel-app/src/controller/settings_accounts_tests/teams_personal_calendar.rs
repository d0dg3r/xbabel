use super::*;
use xbabel_core::ContextKind;

/// The Personal Teams page never holds a calendar-scoped Graph token, so a
/// **CalendarSource** for it could only ever report the token error.
#[test]
fn adding_a_teams_personal_account_creates_no_calendar_source() {
    let mut hub = HubController::boot(
        HubConfig::default(),
        Box::new(SqliteHubStore::open_in_memory().expect("store")),
    )
    .expect("boot");

    hub.add_teams_account("Privat", TeamsAccountKind::Personal, ContextKind::Personal)
        .expect("teams personal account");

    assert_eq!(hub.config().calendar_sources, []);
}
