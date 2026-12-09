//! A token renewal after an Outlook error reads the Teams **Session** page in the background
//! and fetches that calendar again once the token lands (network-off-the-ui-callbacks
//! ticket 04).

use super::teams_session_page::{RunningOrgSession, running_org_session, wait_until};
use super::*;
use std::time::{Duration, Instant};

const NOW: i64 = 1_800_000_000;

/// The Org **Session** with its Outlook **CalendarSource** «Arbeit Kalender».
fn org_session_with_outlook_calendar() -> RunningOrgSession {
    let mut session = running_org_session();
    session.hub.config.calendar_sources.push(CalendarSourceConfig {
        id: "cal-outlook".into(),
        account_id: session.account_id.clone(),
        kind: CalendarSourceKind::OutlookTeams,
        context: ContextKind::Work,
        name: "Arbeit Kalender".into(),
        color_hex: "#60A5FA".into(),
        enabled: true,
        writable: false,
        url: "https://graph.microsoft.com/v1.0/me/calendars/primary".into(),
        username: None,
    });
    session
}

fn outlook_lifetime_error() -> SourceSyncError {
    SourceSyncError {
        source_id: "cal-outlook".into(),
        source_name: "Arbeit Kalender".into(),
        message: "Outlook calendarView HTTP 401: {\"error\":{\"code\":\"InvalidAuthenticationToken\",\"message\":\"Invalid token lifetime.\"}}".into(),
    }
}

/// One sync whose calendar half lands with the Outlook token lifetime error.
fn sync_with_outlook_lifetime_error(session: &mut RunningOrgSession) {
    session.hub.begin_hub_sync(NOW).expect("sync starts");
    session
        .hub
        .apply_calendar_sync(Vec::new(), 0, vec![outlook_lifetime_error()], NOW)
        .expect("applied");
}

#[test]
fn an_outlook_lifetime_error_returns_while_the_page_reader_holds() {
    let mut session = org_session_with_outlook_calendar();

    let started = Instant::now();
    sync_with_outlook_lifetime_error(&mut session);

    assert!(started.elapsed() < Duration::from_secs(1));
    wait_until(|| session.reader.reads() == 1);
}
