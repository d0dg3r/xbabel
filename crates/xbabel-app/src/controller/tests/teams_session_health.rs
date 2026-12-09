//! The Session health probe of the 15-second round runs off the tick (ticket 02).

use super::teams_session_page::running_org_session;
use super::*;
use std::time::{Duration, Instant};

#[test]
fn the_session_health_round_returns_while_the_page_reader_holds_its_probe() {
    let mut session = running_org_session();

    let started = Instant::now();
    session.hub.refresh_teams_session_health();

    assert!(started.elapsed() < Duration::from_secs(1));
    super::teams_session_page::wait_until(|| session.reader.probes() == 1);
}
