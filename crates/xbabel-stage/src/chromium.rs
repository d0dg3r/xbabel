//! Isolated Chromium `--app` MeetingStage launcher and profile partitioner.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use xbabel_core::{
    AccountId, ChromiumProfileLock, ContextKind, ManagedProcess, MeetingLink, MeetingPlatform,
    OsProcessSpawner, ProcessCommand, ProcessSpawner, ProviderError,
};

use crate::cdp::{cdp_navigate, cdp_toggle_mute, pick_free_port, wait_for_page_target};
use crate::{MeetingStageController, StageRoute, route_meeting};

pub use xbabel_core::{
    meeting_stage_partition, stage_partition_name, stage_profile_dir,
    stage_profile_dir_for_partition,
};

/// Chromium `--app` argv for a MeetingStage. Spawn goes through `ProcessSpawner`.
pub fn stage_chromium_command(
    binary: &str,
    profile_dir: &Path,
    port: u16,
    partition: &str,
    url: &str,
) -> ProcessCommand {
    ProcessCommand {
        program: binary.to_string(),
        args: vec![
            format!("--app={url}"),
            format!("--user-data-dir={}", profile_dir.display()),
            format!("--remote-debugging-port={port}"),
            format!("--class=xbabel-stage-{partition}"),
            "--ozone-platform-hint=auto".into(),
            "--enable-features=WebRTCPipeWireCapturer".into(),
            "--no-first-run".into(),
            "--no-default-browser-check".into(),
        ],
    }
}

/// Effective Stage route for Feature #1: Teams runs inside `EmbeddedChromium` with
/// isolated per-account profile partitions while SIP remains `NativeCall`.
pub fn effective_stage_route(platform: MeetingPlatform) -> StageRoute {
    match platform {
        MeetingPlatform::Teams => StageRoute::EmbeddedChromium,
        other => route_meeting(other),
    }
}

struct RunningStage {
    partition: String,
    debug_port: u16,
    /// `None` when the window belongs to a live Teams Session. Leaving it must not kill that process.
    child: Option<Box<dyn ManagedProcess>>,
}

/// Launches and controls an isolated Chromium `--app` window via CDP.
pub struct ChromiumStageController {
    profiles_root: PathBuf,
    running: Option<RunningStage>,
    spawner: Box<dyn ProcessSpawner>,
    profile_lock: Arc<Mutex<ChromiumProfileLock>>,
}

impl ChromiumStageController {
    pub fn new(profiles_root: PathBuf) -> Self {
        Self::with_runtime(
            profiles_root,
            Arc::new(Mutex::new(ChromiumProfileLock::default())),
            Box::new(OsProcessSpawner),
        )
    }

    pub fn with_runtime(
        profiles_root: PathBuf,
        profile_lock: Arc<Mutex<ChromiumProfileLock>>,
        spawner: Box<dyn ProcessSpawner>,
    ) -> Self {
        Self {
            profiles_root,
            running: None,
            spawner,
            profile_lock,
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, ChromiumProfileLock> {
        self.profile_lock
            .lock()
            .unwrap_or_else(|err| err.into_inner())
    }

    fn kill_running(&mut self) {
        if let Some(mut stage) = self.running.take()
            && let Some(child) = stage.child.as_mut()
        {
            child.stop();
            self.lock().release(&stage.partition);
        }
    }

    fn clear_if_exited(&mut self) {
        let exited = self
            .running
            .as_mut()
            .is_some_and(|stage| stage.child.as_mut().is_some_and(|child| child.try_exited()));
        if exited && let Some(stage) = self.running.take() {
            self.lock().release(&stage.partition);
        }
    }

    fn navigate_port(&self, port: u16, url: &str) -> Result<(), ProviderError> {
        let target = wait_for_page_target(port, Duration::from_secs(2))?;
        cdp_navigate(&target.web_socket_debugger_url, url)
    }

    fn open_with_partition(
        &mut self,
        partition: String,
        profile_dir: PathBuf,
        link: &MeetingLink,
    ) -> Result<(), ProviderError> {
        if matches!(effective_stage_route(link.platform), StageRoute::NativeCall) {
            return Err(ProviderError::new(
                "SIP/NativeCall wird noch nicht über die Embedded MeetingStage geöffnet",
            ));
        }

        self.clear_if_exited();

        // Reuse the active window if the partition matches and its CDP page is still alive.
        if let Some(stage) = self.running.as_ref()
            && stage.partition == partition
            && let Ok(target) = wait_for_page_target(stage.debug_port, Duration::from_millis(600))
            && cdp_navigate(&target.web_socket_debugger_url, &link.url).is_ok()
        {
            return Ok(());
        }

        // Switching accounts/contexts or recovering a dead target starts a clean instance.
        self.kill_running();
        self.lock().try_acquire(&partition)?;

        let binary = self.spawner.chromium_binary().ok_or_else(|| {
            self.lock().release(&partition);
            ProviderError::new(
                "Kein Chromium/Chrome-Binary gefunden (/usr/bin/chromium, google-chrome)",
            )
        })?;
        fs::create_dir_all(&profile_dir).map_err(|err| {
            self.lock().release(&partition);
            ProviderError::new(format!(
                "Stage-Profilverzeichnis '{}' erstellen fehlgeschlagen: {err}",
                profile_dir.display()
            ))
        })?;

        let port = match pick_free_port() {
            Ok(port) => port,
            Err(err) => {
                self.lock().release(&partition);
                return Err(err);
            }
        };
        let command = stage_chromium_command(&binary, &profile_dir, port, &partition, &link.url);
        let child = match self.spawner.spawn(&command) {
            Ok(child) => child,
            Err(err) => {
                self.lock().release(&partition);
                return Err(err);
            }
        };

        self.running = Some(RunningStage {
            partition,
            debug_port: port,
            child: Some(child),
        });
        Ok(())
    }
}

impl MeetingStageController for ChromiumStageController {
    fn open_stage(
        &mut self,
        account_id: &AccountId,
        link: &MeetingLink,
    ) -> Result<(), ProviderError> {
        let inferred_context = if account_id.0.contains("org") || account_id.0.contains("work") {
            ContextKind::Work
        } else {
            ContextKind::Personal
        };
        self.open_stage_in_context(account_id, inferred_context, link, None)
    }

    fn open_stage_in_context(
        &mut self,
        account_id: &AccountId,
        context: ContextKind,
        link: &MeetingLink,
        talk_base_url: Option<&str>,
    ) -> Result<(), ProviderError> {
        let partition = meeting_stage_partition(account_id, context, link, talk_base_url);
        let profile_dir = stage_profile_dir_for_partition(&self.profiles_root, &partition);
        self.open_with_partition(partition, profile_dir, link)
    }

    fn show_borrowed_session(
        &mut self,
        account_id: &AccountId,
        context: ContextKind,
        link: &MeetingLink,
        debug_port: u16,
    ) -> Result<(), ProviderError> {
        if matches!(effective_stage_route(link.platform), StageRoute::NativeCall) {
            return Err(ProviderError::new(
                "SIP/NativeCall wird noch nicht über die Embedded MeetingStage geöffnet",
            ));
        }
        self.navigate_port(debug_port, &link.url)?;
        self.kill_running();
        self.running = Some(RunningStage {
            partition: stage_partition_name(account_id, context),
            debug_port,
            child: None,
        });
        Ok(())
    }

    fn return_borrowed_session(&mut self, return_url: &str) -> Result<(), ProviderError> {
        let port = self.running.as_ref().map(|stage| stage.debug_port);
        if let Some(port) = port {
            self.navigate_port(port, return_url)?;
        }
        self.running = None;
        Ok(())
    }

    fn toggle_mute(&mut self) -> Result<String, ProviderError> {
        self.clear_if_exited();
        let port = self
            .running
            .as_ref()
            .map(|stage| stage.debug_port)
            .ok_or_else(|| ProviderError::new("Keine aktive MeetingStage zum Stummschalten"))?;
        let target = wait_for_page_target(port, Duration::from_secs(2))?;
        cdp_toggle_mute(&target.web_socket_debugger_url)
    }

    fn close_stage(&mut self) -> Result<(), ProviderError> {
        self.kill_running();
        Ok(())
    }
}

impl Drop for ChromiumStageController {
    fn drop(&mut self) {
        self.kill_running();
    }
}
