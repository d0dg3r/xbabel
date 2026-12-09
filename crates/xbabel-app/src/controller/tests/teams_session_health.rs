//! The Session health probe of the 15-second round runs off the tick (ticket 02).

use super::teams_session_page::{RunningOrgSession, running_org_session, wait_until};
use super::*;
use std::time::{Duration, Instant};
use xbabel_teams::session::{MsalStorageSummary, TeamsSessionProbe, TeamsSessionState};

#[test]
fn the_session_health_round_returns_while_the_page_reader_holds_its_probe() {
    let mut session = running_org_session();

    let started = Instant::now();
    session.hub.refresh_teams_session_health();

    assert!(started.elapsed() < Duration::from_secs(1));
    wait_until(|| session.reader.probes() == 1);
}

/// A page that is still loading: the **Session** is offline.
fn offline_probe() -> TeamsSessionProbe {
    TeamsSessionProbe {
        session_state: TeamsSessionState::Loading,
        target_url: "about:blank".into(),
        target_title: String::new(),
        storage: MsalStorageSummary::default(),
        has_msal_encryption_cookie: false,
        cookie_count: 0,
        hydrated: false,
    }
}

fn account_status_text(session: &mut RunningOrgSession) -> String {
    session
        .hub
        .select_settings_account(session.account_id.clone());
    session
        .hub
        .settings_account_detail()
        .expect("detail")
        .status_text
}

#[test]
fn a_session_whose_probe_finishes_offline_shows_as_offline_after_the_next_round() {
    let mut session = running_org_session();
    session.hub.resolve_interface_language("en");
    session.reader.answer_probe(offline_probe());
    session.hub.refresh_teams_session_health();
    wait_until(|| {
        !session
            .hub
            .teams_runtime()
            .session_probe_pending(&session.account_id)
    });
    assert_eq!(account_status_text(&mut session), "Ready");

    session.hub.refresh_teams_session_health();

    assert_eq!(account_status_text(&mut session), "Offline");
}

#[test]
fn a_session_probe_still_running_is_not_started_a_second_time() {
    let mut session = running_org_session();
    session.hub.refresh_teams_session_health();
    wait_until(|| session.reader.probes() == 1);

    session.hub.refresh_teams_session_health();
    std::thread::sleep(Duration::from_millis(100));

    assert_eq!(session.reader.probes(), 1);
}

#[test]
fn the_shell_leaves_the_session_health_probe_to_the_hub() {
    let ui_stage = include_str!("../../ui_stage.rs");
    let round = ui_stage
        .split("fn poll_and_notify_reminders")
        .nth(1)
        .expect("15-second round");

    assert!(round.contains("self.hub.refresh_teams_session_health()"));
    assert!(!round.contains("teams_runtime"));
}
