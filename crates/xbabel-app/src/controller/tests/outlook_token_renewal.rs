//! A token renewal after an Outlook error reads the Teams **Session** page in the background
//! and fetches that calendar again once the token lands (network-off-the-ui-callbacks
//! ticket 04).

use super::teams_session_page::{RunningOrgSession, running_org_session, wait_until};
use super::*;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use xbabel_calendar::sync::FetchedCalendar;
use xbabel_core::outlook_graph_secret_key;

const NOW: i64 = 1_800_000_000;

/// The Org **Session** with the Outlook **CalendarSource** its Teams **Account** brings.
fn org_session_with_outlook_calendar() -> RunningOrgSession {
    let session = running_org_session();
    assert_eq!(outlook_calendar_id(&session), "src-teams-1");
    session
}

fn outlook_calendar_id(session: &RunningOrgSession) -> String {
    session
        .hub
        .config()
        .calendar_sources
        .iter()
        .find(|source| {
            source.kind == CalendarSourceKind::OutlookTeams
                && source.account_id == session.account_id
        })
        .map(|source| source.id.clone())
        .expect("outlook calendar")
}

fn outlook_lifetime_error() -> SourceSyncError {
    SourceSyncError {
        source_id: "src-teams-1".into(),
        source_name: "Arbeit".into(),
        message: "Outlook calendarView HTTP 401: {\"error\":{\"code\":\"InvalidAuthenticationToken\",\"message\":\"Invalid token lifetime.\"}}".into(),
    }
}

/// One sync whose calendar half lands with the Outlook token lifetime error.
fn sync_with_outlook_lifetime_error(session: &mut RunningOrgSession) {
    session.hub.begin_hub_sync(NOW).expect("sync starts");
    session
        .hub
        .apply_calendar_sync(
            FetchedCalendar {
                errors: vec![outlook_lifetime_error()],
                ..FetchedCalendar::default()
            },
            NOW,
        )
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

/// The renewal read answers `token` and the next tick takes it.
fn renewal_lands(session: &mut RunningOrgSession, token: Option<&str>) {
    session.reader.answer(token);
    sync_with_outlook_lifetime_error(session);
    wait_until(|| {
        !session
            .hub
            .teams_runtime()
            .graph_token_read_pending(&session.account_id)
    });
    session.hub.take_teams_graph_tokens();
}

#[test]
fn a_renewed_graph_token_makes_the_outlook_calendar_fetch_due_again() {
    let mut session = org_session_with_outlook_calendar();

    renewal_lands(&mut session, Some("graph-token-fresh"));

    let refetch = session.hub.take_calendar_refetch().expect("refetch due");
    let ids: Vec<&str> = refetch
        .sources
        .iter()
        .map(|source| source.id.as_str())
        .collect();
    assert_eq!(ids, ["src-teams-1"]);
}

#[test]
fn a_renewed_graph_token_is_written_to_the_keyring_once() {
    let mut session = org_session_with_outlook_calendar();

    renewal_lands(&mut session, Some("graph-token-fresh"));

    assert_eq!(session.keyring_writes.load(Ordering::SeqCst), 1);
    let stored = session
        .hub
        .secrets_mut()
        .get_secret(&outlook_graph_secret_key(&session.account_id))
        .expect("keyring");
    assert_eq!(stored.as_deref(), Some("graph-token-fresh"));
}

#[test]
fn a_renewal_that_finds_no_graph_token_fetches_nothing_again() {
    let mut session = org_session_with_outlook_calendar();

    renewal_lands(&mut session, None);

    assert!(session.hub.take_calendar_refetch().is_none());
}

/// The sign-in window's read finds no token; the windowless restart's read finds one.
#[test]
fn a_later_read_that_finds_a_graph_token_still_makes_the_outlook_calendar_fetch_due_again() {
    let mut session = org_session_with_outlook_calendar();
    renewal_lands(&mut session, None);

    session.reader.answer(Some("graph-token-fresh"));
    session.hub.refresh_teams_graph_tokens();
    wait_until(|| {
        !session
            .hub
            .teams_runtime()
            .graph_token_read_pending(&session.account_id)
    });
    session.hub.take_teams_graph_tokens();

    assert!(session.hub.take_calendar_refetch().is_some());
}

#[test]
fn a_renewal_that_finds_no_graph_token_leaves_the_calendar_error_in_place() {
    let mut session = org_session_with_outlook_calendar();

    renewal_lands(&mut session, None);

    let errors: Vec<&str> = session
        .hub
        .last_sync_errors()
        .iter()
        .map(|error| error.source_id.as_str())
        .collect();
    assert_eq!(errors, ["src-teams-1"]);
}

#[test]
fn a_refetched_outlook_calendar_clears_its_lifetime_error() {
    let mut session = org_session_with_outlook_calendar();
    renewal_lands(&mut session, Some("graph-token-fresh"));
    let refetch = session.hub.take_calendar_refetch().expect("refetch due");

    session
        .hub
        .apply_calendar_refetch(refetch, FetchedCalendar::default())
        .expect("applied");

    assert!(session.hub.last_sync_errors().is_empty());
}

#[test]
fn the_shell_fetches_the_outlook_calendar_again_from_the_tick() {
    let ui_settings = include_str!("../../ui_settings/mod.rs");
    let hub_tick = include_str!("../../hub_tick.rs");

    assert!(!ui_settings.contains("renew_graph_tokens_after_outlook_lifetime_errors"));
    assert!(ui_settings.contains("self.hub.take_calendar_refetch()"));
    assert!(hub_tick.contains("self.start_calendar_refetch(cx)"));
}
