//! A Teams **Session** start as begin / pending / take. The begin acquires the profile lock,
//! reserves the DevTools pipe and spawns Chromium; clearing earlier Chromium processes of the profile and
//! waiting for the DevTools page target run in the background; a later take hands over the
//! finished start. The caller never waits for Chromium. A begin while the background part of a
//! cancelled start of the same profile still runs defers its spawn to its own background part,
//! which first waits for the cancelled one, so that one never clears the new Chromium.

use std::mem;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use xbabel_core::cdp::wait_for_page_target;
use xbabel_core::cdp_pipe::DevtoolsId;
use xbabel_core::{AccountId, ManagedProcess, ProcessCommand, ProcessSpawner, ProviderError};

use super::cookie_settings::allow_renewal_frame;
use super::saved_tabs::forget;
use super::{RunningTeamsSession, TeamsLaunchMode, TeamsSessionManager, TeamsSessionSpec};

/// The stable code of a start that was stopped before it was taken; the **Hub** catalog maps it
/// to the sentence of its **InterfaceLanguage**.
pub const TEAMS_START_CANCELLED: &str = "Teams-Start abgebrochen";

/// Waits until a started Chromium reports a DevTools page target. Production polls DevTools;
/// a test installs one that holds until released.
pub trait TeamsSessionReadiness: Send + Sync {
    /// `Err` when no page target appeared within `timeout`.
    fn wait_for_page(&self, devtools: DevtoolsId, timeout: Duration) -> Result<(), ProviderError>;
}

/// The readiness of a real Chromium: polls its page targets on the DevTools pipe.
pub struct DevToolsReadiness;

impl TeamsSessionReadiness for DevToolsReadiness {
    fn wait_for_page(&self, devtools: DevtoolsId, timeout: Duration) -> Result<(), ProviderError> {
        wait_for_page_target(devtools, timeout).map(|_| ())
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

/// Set once a start no longer clears or spawns on its profile: right at the begin when it
/// spawned there, otherwise when its background part is past the deferred spawn.
#[derive(Clone, Default)]
pub(super) struct ProfileSettled(Arc<(Mutex<bool>, Condvar)>);

impl ProfileSettled {
    fn set(&self) {
        *self.0.0.lock().unwrap_or_else(|err| err.into_inner()) = true;
        self.0.1.notify_all();
    }

    pub(super) fn is_set(&self) -> bool {
        *self.0.0.lock().unwrap_or_else(|err| err.into_inner())
    }

    /// Only ever called from a background part.
    fn wait(&self) {
        let mut set = self.0.0.lock().unwrap_or_else(|err| err.into_inner());
        while !*set {
            set = self.0.1.wait(set).unwrap_or_else(|err| err.into_inner());
        }
    }
}

/// Sets the profile settled when the deferred section ends, also on an early return.
struct SettleOnDrop(ProfileSettled);

impl Drop for SettleOnDrop {
    fn drop(&mut self) {
        self.0.set();
    }
}

pub(super) struct PendingStart {
    partition: String,
    mode: TeamsLaunchMode,
    devtools: DevtoolsId,
    child: SharedChild,
    settled: ProfileSettled,
    background: JoinHandle<Result<(), ProviderError>>,
}

impl PendingStart {
    /// Stops the Chromium of this start, now or as soon as the background part would spawn it.
    /// Never waits for the background part. Returns the partition whose lock it held and the
    /// signal a later begin of that profile waits for in its own background part.
    pub(super) fn cancel(self) -> (String, ProfileSettled) {
        if let StartChild::Running(mut child) =
            mem::replace(&mut *child_slot(&self.child), StartChild::Cancelled)
        {
            child.stop();
        }
        (self.partition, self.settled)
    }
}

/// The spawn the background part makes after clearing earlier processes of the profile.
struct DeferredSpawn {
    /// A cancelled start of this profile that may still clear or spawn on it.
    cancelled_before: Option<ProfileSettled>,
    settled: ProfileSettled,
    profile_dir: PathBuf,
    spawner: Arc<Mutex<Box<dyn ProcessSpawner>>>,
    command: ProcessCommand,
}

/// Clears earlier processes and spawns when the begin deferred it, then waits for the page
/// target. A Chromium that still lives after the timeout counts as started.
fn run_background_part(
    deferred: Option<DeferredSpawn>,
    child: SharedChild,
    readiness: Arc<dyn TeamsSessionReadiness>,
    devtools: DevtoolsId,
    timeout: Duration,
) -> Result<(), ProviderError> {
    if let Some(deferred) = deferred {
        let _settle = SettleOnDrop(deferred.settled.clone());
        if let Some(cancelled_before) = &deferred.cancelled_before {
            cancelled_before.wait();
        }
        if matches!(*child_slot(&child), StartChild::Cancelled) {
            return Err(ProviderError::new(TEAMS_START_CANCELLED));
        }
        super::stop_orphaned_chromium(&deferred.profile_dir);
        if matches!(*child_slot(&child), StartChild::Cancelled) {
            return Err(ProviderError::new(TEAMS_START_CANCELLED));
        }
        allow_renewal_frame(&deferred.profile_dir);
        let _ = forget(&deferred.profile_dir);
        let mut spawned = deferred
            .spawner
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .spawn(&deferred.command)?;
        let mut slot = child_slot(&child);
        if matches!(*slot, StartChild::Cancelled) {
            spawned.stop();
            return Err(ProviderError::new(TEAMS_START_CANCELLED));
        }
        *slot = StartChild::Running(spawned);
    }
    if let Err(err) = readiness.wait_for_page(devtools, timeout)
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
    ) -> Result<DevtoolsId, ProviderError> {
        self.stop_session(&spec.account_id);
        let partition = spec.partition_name.clone();
        self.lock().try_acquire(&partition)?;
        let (profile_dir, devtools, command) =
            match self.prepare_chromium(spec, mode, entry_url, &partition) {
                Ok(prepared) => prepared,
                Err(err) => {
                    self.lock().release(&partition);
                    return Err(err);
                }
            };
        let cancelled_before = self
            .cancelled_starts
            .remove(&partition)
            .filter(|settled| !settled.is_set());
        let settled = ProfileSettled::default();
        let (child, deferred) =
            if cancelled_before.is_some() || super::has_orphaned_chromium(&profile_dir) {
                let deferred = DeferredSpawn {
                    cancelled_before,
                    settled: settled.clone(),
                    profile_dir,
                    spawner: Arc::clone(&self.spawner),
                    command,
                };
                (StartChild::NotYet, Some(deferred))
            } else {
                settled.set();
                allow_renewal_frame(&profile_dir);
                let _ = forget(&profile_dir);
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
                run_background_part(deferred, child, readiness, devtools, timeout)
            })
        };
        self.pending_starts.insert(
            spec.account_id.clone(),
            PendingStart {
                partition,
                mode,
                devtools,
                child,
                settled,
                background,
            },
        );
        Ok(devtools)
    }

    /// A stopped start may still clear earlier Chromium or spawn on its profile: its background
    /// part has not passed the deferred spawn yet. Replacing a profile now would race it.
    /// Never waits.
    pub fn stopped_start_still_settling(&self) -> bool {
        self.cancelled_starts
            .values()
            .any(|settled| !settled.is_set())
    }

    /// This **Account** has a begun start that was not taken yet.
    pub fn session_start_pending(&self, account_id: &AccountId) -> bool {
        self.pending_starts.contains_key(account_id)
    }

    /// This **Account**'s Chromium runs with a window, or its begun start will show one.
    pub fn has_window(&self, account_id: &AccountId) -> bool {
        let starting = self.pending_starts.get(account_id).map(|start| start.mode);
        starting.or(self.launch_mode(account_id)) == Some(TeamsLaunchMode::Visible)
    }

    /// Asks the running **Session**'s page to come to the front. Never waits; a page that does
    /// not answer changes nothing for the user, so the refusal is dropped. A window that is
    /// still starting comes up in front by itself.
    pub fn bring_to_front(&self, account_id: &AccountId) {
        let Some(devtools) = self.sessions.get(account_id).map(|s| s.devtools) else {
            return;
        };
        let reader = Arc::clone(&self.page_reader);
        thread::spawn(move || {
            let _ = reader.bring_to_front(devtools);
        });
    }

    /// The starts whose background part finished since the last take. A started one is a
    /// running **Session** from now on; a failed one released its profile lock. Never waits.
    pub fn take_session_starts(&mut self) -> Vec<(AccountId, Result<DevtoolsId, ProviderError>)> {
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
                    .unwrap_or_else(|_| Err(ProviderError::new(TEAMS_START_CANCELLED)));
                let child = mem::replace(&mut *child_slot(&start.child), StartChild::Cancelled);
                match (&outcome, child) {
                    (Ok(()), StartChild::Running(child)) => {
                        self.sessions.insert(
                            account_id.clone(),
                            RunningTeamsSession {
                                partition: start.partition,
                                mode: start.mode,
                                devtools: start.devtools,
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
                Some((account_id, outcome.map(|()| start.devtools)))
            })
            .collect()
    }
}
