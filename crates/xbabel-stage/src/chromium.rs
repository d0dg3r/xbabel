//! Isolated Chromium `--app` MeetingStage launcher and profile partitioner.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use xbabel_core::{
    AccountId, ChromiumProfileLock, ContextKind, ManagedProcess, MeetingLink, MeetingPlatform,
    OsProcessSpawner, ProcessCommand, ProcessSpawner, ProviderError, detect_meeting_platform,
};

use crate::cdp::{cdp_navigate, cdp_toggle_mute, wait_for_page_target};
use crate::{MeetingStageController, StageRoute, route_meeting};
use xbabel_core::cdp_pipe::{self, DevtoolsId};

pub use xbabel_core::{
    meeting_stage_partition, stage_partition_name, stage_profile_dir,
    stage_profile_dir_for_partition,
};

/// Message when a meeting link is not `https://` (audit B2).
pub const NOT_HTTPS: &str = "Meeting-Links öffnen sich nur über https";

/// Message when the running Teams page would be borrowed for a link that is no Teams meeting.
pub const NOT_A_TEAMS_MEETING: &str = "Nur ein Teams-Meeting öffnet sich in der Teams-Session";

/// Refuses a meeting link that is not `https://` before any lock or spawn.
fn require_https(link: &MeetingLink) -> Result<(), ProviderError> {
    if link.url.trim().to_ascii_lowercase().starts_with("https://") {
        Ok(())
    } else {
        Err(ProviderError::new(NOT_HTTPS))
    }
}

/// Chromium `--app` argv for a MeetingStage. Spawn goes through `ProcessSpawner`.
pub fn stage_chromium_command(
    binary: &str,
    profile_dir: &Path,
    devtools: DevtoolsId,
    partition: &str,
    url: &str,
) -> ProcessCommand {
    ProcessCommand {
        program: binary.to_string(),
        args: vec![
            format!("--app={url}"),
            format!("--user-data-dir={}", profile_dir.display()),
            "--remote-debugging-pipe".into(),
            format!("--class=xbabel-stage-{partition}"),
            "--ozone-platform-hint=auto".into(),
            "--enable-features=WebRTCPipeWireCapturer".into(),
            "--no-first-run".into(),
            "--no-default-browser-check".into(),
        ],
        devtools: Some(devtools),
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
    devtools: DevtoolsId,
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

    fn navigate_page(&self, devtools: DevtoolsId, url: &str) -> Result<(), ProviderError> {
        let target = wait_for_page_target(devtools, Duration::from_secs(2))?;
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
                "SIP-Anrufe öffnen sich noch nicht im Meeting-Fenster",
            ));
        }

        self.clear_if_exited();

        // Reuse the active window if the partition matches and its CDP page is still alive.
        if let Some(stage) = self.running.as_ref()
            && stage.partition == partition
            && let Ok(target) = wait_for_page_target(stage.devtools, Duration::from_millis(600))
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
        let _ = crate::saved_tabs::forget(&profile_dir);

        let devtools = cdp_pipe::reserve();
        let command =
            stage_chromium_command(&binary, &profile_dir, devtools, &partition, &link.url);
        let child = match self.spawner.spawn(&command) {
            Ok(child) => child,
            Err(err) => {
                self.lock().release(&partition);
                return Err(err);
            }
        };

        self.running = Some(RunningStage {
            partition,
            devtools,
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
        require_https(link)?;
        let partition = meeting_stage_partition(account_id, context, link, talk_base_url);
        let profile_dir = stage_profile_dir_for_partition(&self.profiles_root, &partition);
        self.open_with_partition(partition, profile_dir, link)
    }

    fn show_borrowed_session(
        &mut self,
        account_id: &AccountId,
        context: ContextKind,
        link: &MeetingLink,
        devtools: DevtoolsId,
    ) -> Result<(), ProviderError> {
        if matches!(effective_stage_route(link.platform), StageRoute::NativeCall) {
            return Err(ProviderError::new(
                "SIP-Anrufe öffnen sich noch nicht im Meeting-Fenster",
            ));
        }
        require_https(link)?;
        if detect_meeting_platform(&link.url) != Some(MeetingPlatform::Teams) {
            return Err(ProviderError::new(NOT_A_TEAMS_MEETING));
        }
        self.navigate_page(devtools, &link.url)?;
        self.kill_running();
        self.running = Some(RunningStage {
            partition: stage_partition_name(account_id, context),
            devtools,
            child: None,
        });
        Ok(())
    }

    fn return_borrowed_session(&mut self, return_url: &str) -> Result<(), ProviderError> {
        let devtools = self.running.as_ref().map(|stage| stage.devtools);
        if let Some(devtools) = devtools {
            self.navigate_page(devtools, return_url)?;
        }
        self.running = None;
        Ok(())
    }

    fn toggle_mute(&mut self) -> Result<String, ProviderError> {
        self.clear_if_exited();
        let devtools = self
            .running
            .as_ref()
            .map(|stage| stage.devtools)
            .ok_or_else(|| ProviderError::new("Kein offenes Meeting-Fenster zum Stummschalten"))?;
        let target = wait_for_page_target(devtools, Duration::from_secs(2))?;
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
