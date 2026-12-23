//! The **Hub**'s tick, driven by hand until a Slack action or load has landed.

use super::*;
use std::time::{Duration, Instant};

fn tick(hub: &mut HubController) {
    hub.take_slack_boot_probes();
    hub.refresh_stream(12);
    hub.poll_chat_actions();
    hub.poll_open_history();
}

/// Tick until `done`, at most eight seconds.
pub(super) fn tick_until(
    hub: &mut HubController,
    what: &str,
    done: impl Fn(&HubController) -> bool,
) {
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        tick(hub);
        if done(hub) {
            return;
        }
        assert!(Instant::now() < deadline, "{what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Give a started action time to reach the mock and come back.
pub(super) fn settle(hub: &mut HubController) {
    for _ in 0..20 {
        hub.poll_chat_actions();
        hub.poll_open_history();
        std::thread::sleep(Duration::from_millis(10));
    }
}
