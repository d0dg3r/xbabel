//! Desktop services the running **Hub** starts before its window exists: Teams
//! **Session**s, the live Teams bridge, tray, hotkeys, call devices and Jitsi. A shell
//! test builds the view without them.

use super::*;

/// The live Teams events the **Hub** view applies.
pub(crate) type LiveTeamsReceiver =
    tokio::sync::mpsc::UnboundedReceiver<controller::LiveTeamsEvent>;

pub(crate) fn start_desktop_services(
    hub: &mut HubController,
    tokio_runtime: &std::sync::Arc<tokio::runtime::Runtime>,
    paths: &XdgPaths,
    profile_lock: std::sync::Arc<std::sync::Mutex<ChromiumProfileLock>>,
) -> LiveTeamsReceiver {
    let teams_sessions = TeamsSessionManager::with_runtime(
        paths.profiles_dir.clone(),
        profile_lock,
        Box::new(xbabel_core::OsProcessSpawner),
        std::time::Duration::from_secs(5),
    );
    hub.attach_teams_runtime(teams_sessions);
    let (live_tx, live_rx) = tokio::sync::mpsc::unbounded_channel::<controller::LiveTeamsEvent>();
    let live_bridge =
        controller::TokioLiveTeamsBridge::new(tokio_runtime.handle().clone(), live_tx);
    hub.set_live_teams_bridge(Box::new(live_bridge));
    hub.open_hub(HubOpenMode::Interactive);
    linux_tray::install_from_session_environment(hub);
    linux_hotkeys::install_from_session_environment(hub);
    computer_call_devices::install_pipewire_at_hub_start(hub);
    computer_voice::install_at_hub_start(hub);
    jitsi_call::install_at_hub_start(hub, tokio_runtime.handle());
    let screen = std::env::var("XBABEL_SCREEN").ok();
    #[cfg(feature = "screenshot-fixtures")]
    hub.attach_dev_fixtures(screen.as_deref(), Local::now().timestamp());
    hub.apply_named_screen_state(screen.as_deref());
    live_rx
}
