//! A Teams **Session** start as begin / pending / take. The begin acquires the profile lock,
//! picks the port and spawns Chromium; clearing earlier Chromium processes of the profile and
//! waiting for the DevTools page target run in the background; a later take hands over the
//! finished start. The caller never waits for Chromium.

use std::mem;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use xbabel_core::cdp::wait_for_page_target;
use xbabel_core::{AccountId, ManagedProcess, ProcessCommand, ProcessSpawner, ProviderError};

use super::{
    RunningTeamsSession, TeamsLaunchMode, TeamsSessionManager, TeamsSessionSpec,
    ensure_third_party_cookies_allowed,
};

/// Waits until a started Chromium reports a DevTools page target. Production polls DevTools;
/// a test installs one that holds until released.
pub trait TeamsSessionReadiness: Send + Sync {
    /// `Err` when no page target appeared within `timeout`.
    fn wait_for_page(&self, debug_port: u16, timeout: Duration) -> Result<(), ProviderError>;
}

/// The readiness of a real Chromium: polls `/json/list` on the DevTools port.
pub struct DevToolsReadiness;

impl TeamsSessionReadiness for DevToolsReadiness {
    fn wait_for_page(&self, debug_port: u16, timeout: Duration) -> Result<(), ProviderError> {
        wait_for_page_target(debug_port, timeout).map(|_| ())
    }
}

/// The Chromium of a pending start, shared with its background part.
enum StartChild {
    /// The spawn waits in the background until earlier processes of the profile are gone.
    NotYet,
    Running(Box<dyn ManagedProcess>),
    /// The start was stopped before it was taken.
    Cancelled,
}

type SharedChild = Arc<Mutex<StartChild>>;

fn child_slot(child: &SharedChild) -> MutexGuard<'_, StartChild> {
    child.lock().unwrap_or_else(|err| err.into_inner())
}

pub(super) struct PendingStart {
    partition: String,
    mode: TeamsLaunchMode,
    debug_port: u16,
    child: SharedChild,
    background: JoinHandle<Result<(), ProviderError>>,
}

impl PendingStart {
    /// Stops the Chromium of this start, now or as soon as the background part spawns it.
    /// Never waits for the background part. Returns the partition whose lock it held.
    pub(super) fn cancel(self) -> String {
        if let StartChild::Running(mut child) =
            mem::replace(&mut *child_slot(&self.child), StartChild::Cancelled)
        {
            child.stop();
        }
        self.partition
    }
}

/// The spawn the background part makes after clearing earlier processes of the profile.
struct DeferredSpawn {
    profile_dir: PathBuf,
    spawner: Arc<Mutex<Box<dyn ProcessSpawner>>>,
    command: ProcessCommand,
}

/// Clears earlier processes and spawns when the begin deferred it, then waits for the page
/// target. A Chromium that still lives after the timeout counts as started, as the
/// synchronous start does.
fn run_background_part(
    deferred: Option<DeferredSpawn>,
    child: SharedChild,
    readiness: Arc<dyn TeamsSessionReadiness>,
    debug_port: u16,
    timeout: Duration,
) -> Result<(), ProviderError> {
    if let Some(deferred) = deferred {
        super::stop_orphaned_chromium(&deferred.profile_dir);
        ensure_third_party_cookies_allowed(&deferred.profile_dir);
        let mut spawned = deferred
            .spawner
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .spawn(&deferred.command)?;
        let mut slot = child_slot(&child);
        if matches!(*slot, StartChild::Cancelled) {
            spawned.stop();
            return Err(ProviderError::new("Teams-Start abgebrochen"));
        }
        *slot = StartChild::Running(spawned);
    }
    if let Err(err) = readiness.wait_for_page(debug_port, timeout)
        && let StartChild::Running(running) = &mut *child_slot(&child)
        && running.try_exited()
    {
        return Err(err);
    }
    Ok(())
}

impl TeamsSessionManager {
    /// Replaces the DevTools readiness wait (tests).
    pub fn set_readiness(&mut self, readiness: Arc<dyn TeamsSessionReadiness>) {
        self.readiness = readiness;
    }

    /// Begins this **Account**'s Chromium on `entry_url` and returns its DevTools port without
    /// waiting for Chromium. A running **Session** or pending start of the **Account** stops
    /// first. Take the finished start with [`Self::take_session_starts`].
    pub fn begin_session_start(
        &mut self,
        spec: &TeamsSessionSpec,
        mode: TeamsLaunchMode,
        entry_url: &str,
    ) -> Result<u16, ProviderError> {
        self.stop_session(&spec.account_id);
        let partition = spec.partition_name.clone();
        self.lock().try_acquire(&partition)?;
        let (profile_dir, debug_port, command) =
            match self.prepare_chromium(spec, mode, entry_url, &partition) {
                Ok(prepared) => prepared,
                Err(err) => {
                    self.lock().release(&partition);
                    return Err(err);
                }
            };
        let (child, deferred) = if super::has_orphaned_chromium(&profile_dir) {
            let deferred = DeferredSpawn {
                profile_dir,
                spawner: Arc::clone(&self.spawner),
                command,
            };
            (StartChild::NotYet, Some(deferred))
        } else {
            ensure_third_party_cookies_allowed(&profile_dir);
            let spawned = self.spawner().spawn(&command);
            match spawned {
                Ok(child) => (StartChild::Running(child), None),
                Err(err) => {
                    self.lock().release(&partition);
                    return Err(err);
                }
            }
        };
        let child = Arc::new(Mutex::new(child));
        let background = {
            let child = Arc::clone(&child);
            let readiness = Arc::clone(&self.readiness);
            let timeout = self.startup_timeout;
            thread::spawn(move || {
                run_background_part(deferred, child, readiness, debug_port, timeout)
            })
        };
        self.pending_starts.insert(
            spec.account_id.clone(),
            PendingStart {
                partition,
                mode,
                debug_port,
                child,
                background,
            },
        );
        Ok(debug_port)
    }

    /// This **Account** has a begun start that was not taken yet.
    pub fn session_start_pending(&self, account_id: &AccountId) -> bool {
        self.pending_starts.contains_key(account_id)
    }

    /// The starts whose background part finished since the last take. A started one is a
    /// running **Session** from now on; a failed one released its profile lock. Never waits.
    pub fn take_session_starts(&mut self) -> Vec<(AccountId, Result<u16, ProviderError>)> {
        let finished: Vec<AccountId> = self
            .pending_starts
            .iter()
            .filter(|(_, start)| start.background.is_finished())
            .map(|(account_id, _)| account_id.clone())
            .collect();
        finished
            .into_iter()
            .filter_map(|account_id| {
                let start = self.pending_starts.remove(&account_id)?;
                let outcome = start
                    .background
                    .join()
                    .unwrap_or_else(|_| Err(ProviderError::new("Teams-Start abgebrochen")));
                let child = mem::replace(&mut *child_slot(&start.child), StartChild::Cancelled);
                match (&outcome, child) {
                    (Ok(()), StartChild::Running(child)) => {
                        self.sessions.insert(
                            account_id.clone(),
                            RunningTeamsSession {
                                partition: start.partition,
                                mode: start.mode,
                                debug_port: start.debug_port,
                                child,
                            },
                        );
                    }
                    (_, child) => {
                        if let StartChild::Running(mut child) = child {
                            child.stop();
                        }
                        self.lock().release(&start.partition);
                    }
                }
                Some((account_id, outcome.map(|()| start.debug_port)))
            })
            .collect()
    }
}
