//! The Hub start attaches the Jitsi `CallProvider` under the reserved Hub account
//! (ADR-0034). It runs on the app's Tokio runtime.

use std::time::Duration;

use crate::controller::{HubController, jitsi_hub_account_id};
use xbabel_jitsi::{AudioMode, JitsiCallProvider, JitsiJoinOptions, JitsiPorts};

/// Pause between conference requests while Jicofo answers `ready=false`.
const FOCUS_RETRY: Duration = Duration::from_secs(2);
/// A join that cannot reach the XMPP server or log in gives up after this (audit A16).
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);

/// Attaches the Jitsi `CallProvider` on the app's Tokio runtime.
pub fn install_at_hub_start(hub: &mut HubController, runtime: &tokio::runtime::Handle) {
    let options = JitsiJoinOptions {
        display_name: guest_display_name(),
        audio: AudioMode::Platform,
        focus_retry: FOCUS_RETRY,
        connect_timeout: CONNECT_TIMEOUT,
    };
    let provider =
        JitsiCallProvider::start(jitsi_hub_account_id(), runtime, JitsiPorts::live(), options);
    hub.attach_call_provider(Box::new(provider));
}

/// The name other **Participant**s see: the login name of this computer's user.
fn guest_display_name() -> String {
    std::env::var("USER")
        .ok()
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| "xbabel".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::{HubConfig, SqliteHubStore};

    #[test]
    fn the_jitsi_provider_is_attached_after_the_hub_start() {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .expect("runtime");
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = HubController::boot(HubConfig::default(), Box::new(store)).expect("boot");

        install_at_hub_start(&mut hub, runtime.handle());

        assert!(hub.has_call_provider(&jitsi_hub_account_id()));
    }
}
