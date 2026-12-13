//! SIGTERM takes the tray quit path (call-end-and-signaling 05, audit A11): the handler only
//! sets a flag, and the shell tick turns it into `HubController::request_quit`.

use std::sync::atomic::{AtomicBool, Ordering};

static REQUESTED: AtomicBool = AtomicBool::new(false);

/// The SIGTERM handler body: async-signal-safe, it only stores a flag.
pub(crate) fn note_termination() {
    REQUESTED.store(true, Ordering::SeqCst);
}

/// Every tick: a pending SIGTERM asks the **Hub** to quit, once. `true` when the process may
/// end now; with a **Call** the end becomes due through `take_due_quit` after the hangup.
pub(crate) fn poll_termination(hub: &mut crate::controller::HubController) -> bool {
    install_handler();
    REQUESTED.swap(false, Ordering::SeqCst) && hub.request_quit()
}

/// Installed with the first tick, so only the **Hub** process takes SIGTERM this way.
fn install_handler() {
    #[cfg(unix)]
    {
        static INSTALLED: std::sync::Once = std::sync::Once::new();
        INSTALLED.call_once(|| {
            extern "C" fn on_sigterm(_: libc::c_int) {
                note_termination();
            }
            // SAFETY: the handler only stores an atomic flag, which is async-signal-safe.
            unsafe {
                libc::signal(
                    libc::SIGTERM,
                    on_sigterm as extern "C" fn(libc::c_int) as libc::sighandler_t,
                );
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_store::{HubConfig, SqliteHubStore};

    #[test]
    fn a_noted_sigterm_asks_the_hub_to_quit_once() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let mut hub = crate::controller::HubController::boot(HubConfig::default(), Box::new(store))
            .expect("boot");
        assert!(!poll_termination(&mut hub), "no SIGTERM yet");

        note_termination();

        assert!(poll_termination(&mut hub));
        assert!(!poll_termination(&mut hub), "the SIGTERM is taken once");
    }
}
