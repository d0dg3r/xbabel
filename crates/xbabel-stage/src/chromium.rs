//! Isolated Chromium `--app` MeetingStage launcher and profile partitioner.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use xbabel_core::{AccountId, ContextKind, MeetingLink, MeetingPlatform, ProviderError};

use crate::cdp::{
    cdp_navigate, cdp_toggle_mute, detect_chromium_binary, pick_free_port, wait_for_page_target,
};
use crate::{route_meeting, MeetingStageController, StageRoute};

/// Effective Stage route for Feature #1: Teams runs inside `EmbeddedChromium` with
/// isolated per-account profile partitions while SIP remains `NativeCall`.
pub fn effective_stage_route(platform: MeetingPlatform) -> StageRoute {
    match platform {
        MeetingPlatform::Teams => StageRoute::EmbeddedChromium,
        other => route_meeting(other),
    }
}

/// Resolves a filesystem-safe profile partition name per Teams account or Work/Personal context.
pub fn stage_partition_name(account_id: &AccountId, context: ContextKind) -> String {
    let raw = account_id.0.trim();
    if raw.starts_with("teams:") {
        let sanitized: String = raw
            .chars()
            .map(|ch| match ch {
                'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' => ch.to_ascii_lowercase(),
                _ => '-',
            })
            .collect();
        return sanitized.trim_matches('-').to_string();
    }

    match context {
        ContextKind::Work => String::from("work"),
        ContextKind::Personal => String::from("personal"),
    }
}

/// Returns `<profiles_root>/stage/<partition>` for isolated Chromium `--user-data-dir`.
pub fn stage_profile_dir(
    profiles_root: &Path,
    account_id: &AccountId,
    context: ContextKind,
) -> PathBuf {
    profiles_root
        .join("stage")
        .join(stage_partition_name(account_id, context))
}

struct RunningStage {
    partition: String,
    debug_port: u16,
    child: Child,
}

/// Launches and controls an isolated Chromium `--app` window via CDP.
pub struct ChromiumStageController {
    profiles_root: PathBuf,
    running: Option<RunningStage>,
}

impl ChromiumStageController {
    pub fn new(profiles_root: PathBuf) -> Self {
        Self {
            profiles_root,
            running: None,
        }
    }

    fn kill_running(&mut self) {
        if let Some(mut stage) = self.running.take() {
            let _ = stage.child.kill();
            let _ = stage.child.wait();
        }
    }

    fn clear_if_exited(&mut self) {
        let exited = match self.running.as_mut() {
            Some(stage) => matches!(stage.child.try_wait(), Ok(Some(_)) | Err(_)),
            None => false,
        };
        if exited {
            self.running = None;
        }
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

        let binary = detect_chromium_binary().ok_or_else(|| {
            ProviderError::new(
                "Kein Chromium/Chrome-Binary gefunden (/usr/bin/chromium, google-chrome)",
            )
        })?;
        fs::create_dir_all(&profile_dir).map_err(|err| {
            ProviderError::new(format!(
                "Stage-Profilverzeichnis '{}' erstellen fehlgeschlagen: {err}",
                profile_dir.display()
            ))
        })?;

        let port = pick_free_port()?;
        let child = Command::new(binary)
            .arg(format!("--app={}", link.url))
            .arg(format!("--user-data-dir={}", profile_dir.display()))
            .arg(format!("--remote-debugging-port={port}"))
            .arg(format!("--class=xbabel-stage-{partition}"))
            .arg("--ozone-platform-hint=auto")
            .arg("--enable-features=WebRTCPipeWireCapturer")
            .arg("--no-first-run")
            .arg("--no-default-browser-check")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|err| {
                ProviderError::new(format!("Chromium Stage starten fehlgeschlagen ({binary}): {err}"))
            })?;

        self.running = Some(RunningStage {
            partition,
            debug_port: port,
            child,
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
        self.open_stage_in_context(account_id, inferred_context, link)
    }

    fn open_stage_in_context(
        &mut self,
        account_id: &AccountId,
        context: ContextKind,
        link: &MeetingLink,
    ) -> Result<(), ProviderError> {
        let partition = stage_partition_name(account_id, context);
        let profile_dir = stage_profile_dir(&self.profiles_root, account_id, context);
        self.open_with_partition(partition, profile_dir, link)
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
