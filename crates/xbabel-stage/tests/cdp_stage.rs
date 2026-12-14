use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;

use serde_json::json;
use xbabel_core::{AccountId, ContextKind, MeetingLink, MeetingPlatform};
use xbabel_stage::StageRoute;
use xbabel_stage::cdp::{cdp_navigate, cdp_toggle_mute, query_page_targets};
use xbabel_stage::chromium::{
    effective_stage_route, meeting_stage_partition, stage_partition_name, stage_profile_dir,
    stage_profile_dir_for_partition,
};

/// A stand-in browser on a registered DevTools pipe: answers `Target.*` and records every
/// command it gets.
fn stand_in_browser() -> (u16, Arc<Mutex<Vec<serde_json::Value>>>) {
    use std::io::{BufRead, BufReader};
    let (browser_reads, hub_writes) = std::io::pipe().expect("pipe");
    let (hub_reads, mut browser_writes) = std::io::pipe().expect("pipe");
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = seen.clone();
    thread::spawn(move || {
        let mut reader = BufReader::new(browser_reads);
        let mut frame = Vec::new();
        while reader.read_until(0, &mut frame).unwrap_or(0) > 0 {
            frame.pop();
            let command: serde_json::Value = serde_json::from_slice(&frame).expect("json");
            frame.clear();
            log.lock().unwrap().push(command.clone());
            let result = match command["method"].as_str() {
                Some("Target.getTargets") => json!({"targetInfos": [
                    {"targetId": "page-1", "type": "page", "title": "Teams Meeting",
                     "url": "https://teams.microsoft.com/l/meetup-join/abc"},
                    {"targetId": "worker-1", "type": "service_worker", "title": "sw.js",
                     "url": "https://teams.microsoft.com/sw.js"}
                ]}),
                Some("Target.attachToTarget") => json!({"sessionId": "S-page-1"}),
                Some("Runtime.evaluate") => {
                    json!({"result": {"type": "string", "value": "clicked:Mute"}})
                }
                _ => json!({}),
            };
            let mut bytes =
                serde_json::to_vec(&json!({"id": command["id"], "result": result})).expect("bytes");
            bytes.push(0);
            if browser_writes.write_all(&bytes).is_err() {
                break;
            }
        }
    });
    let devtools = xbabel_core::cdp_pipe::reserve();
    xbabel_core::cdp_pipe::register(
        devtools,
        xbabel_core::cdp_pipe::CdpPipe::new(hub_writes, hub_reads),
    );
    (devtools, seen)
}

#[test]
fn reads_only_page_targets_from_the_devtools_pipe() {
    let (devtools, _) = stand_in_browser();

    let targets = query_page_targets(devtools).expect("targets");

    assert_eq!(targets.len(), 1);
    assert_eq!(targets[0].id, "page-1");
    assert_eq!(targets[0].title, "Teams Meeting");
    assert_eq!(
        targets[0].web_socket_debugger_url,
        format!("pipe://{devtools}/page-1")
    );
}

#[test]
fn sends_navigate_and_toggle_mute_on_a_page_session_of_the_pipe() {
    let (devtools, seen) = stand_in_browser();
    let page = format!("pipe://{devtools}/page-1");

    cdp_navigate(&page, "https://teams.microsoft.com/l/meetup-join/next").expect("navigate");
    let muted = cdp_toggle_mute(&page).expect("mute");

    assert_eq!(muted, "clicked:Mute");
    let seen = seen.lock().unwrap().clone();
    let navigate = seen
        .iter()
        .find(|command| command["method"] == "Page.navigate")
        .expect("navigate sent");
    assert_eq!(navigate["sessionId"], "S-page-1");
    assert_eq!(
        navigate["params"]["url"],
        "https://teams.microsoft.com/l/meetup-join/next"
    );
    assert!(seen.iter().any(
        |command| command["method"] == "Runtime.evaluate" && command["sessionId"] == "S-page-1"
    ));
    assert!(
        seen.iter()
            .any(|command| command["method"] == "Target.detachFromTarget")
    );
}

#[test]
fn a_stage_chromium_command_uses_the_devtools_pipe_and_no_port() {
    let command = xbabel_stage::chromium::stage_chromium_command(
        "chromium",
        std::path::Path::new("/tmp/xbabel/stage/work"),
        42,
        "work",
        "https://meet.jit.si/room",
    );

    assert_eq!(command.devtools, Some(42));
    assert!(
        command
            .args
            .iter()
            .any(|arg| arg == "--remote-debugging-pipe")
    );
    assert!(
        !command
            .args
            .iter()
            .any(|arg| arg.starts_with("--remote-debugging-port"))
    );
}

#[test]
fn resolves_stage_profile_partition_per_context_and_teams_account() {
    let base = PathBuf::from("/tmp/xbabel-profiles");
    let org_account = AccountId("teams:org:contoso".to_string());
    let personal_account = AccountId("teams:personal:joe".to_string());
    let cal_account = AccountId("icloud:privat".to_string());

    assert_eq!(
        stage_partition_name(&org_account, ContextKind::Work),
        "teams-org-contoso"
    );
    assert_eq!(
        stage_partition_name(&personal_account, ContextKind::Personal),
        "teams-personal-joe"
    );
    assert_eq!(
        stage_partition_name(&cal_account, ContextKind::Work),
        "work"
    );
    assert_eq!(
        stage_partition_name(&cal_account, ContextKind::Personal),
        "personal"
    );

    assert_eq!(
        stage_profile_dir(&base, &org_account, ContextKind::Work),
        PathBuf::from("/tmp/xbabel-profiles/stage/teams-org-contoso")
    );
    assert_eq!(
        stage_profile_dir(&base, &cal_account, ContextKind::Personal),
        PathBuf::from("/tmp/xbabel-profiles/stage/personal")
    );

    assert_eq!(
        effective_stage_route(MeetingPlatform::Teams),
        StageRoute::EmbeddedChromium
    );
    assert_eq!(
        effective_stage_route(MeetingPlatform::Sip),
        StageRoute::NativeCall
    );
    assert_eq!(
        effective_stage_route(MeetingPlatform::Jitsi),
        StageRoute::EmbeddedChromium
    );
}

#[test]
fn talk_and_bbb_stage_profiles_use_meeting_host_partitions() {
    let base = PathBuf::from("/tmp/xbabel-profiles");
    let talk_link = MeetingLink {
        platform: MeetingPlatform::NextcloudTalk,
        url: "https://cloud.work.lan/call/room".into(),
    };
    let bbb_link = MeetingLink {
        platform: MeetingPlatform::BigBlueButton,
        url: "https://bbb.example.org/rooms/x/join".into(),
    };
    assert_eq!(
        meeting_stage_partition(
            &AccountId("talk-1".into()),
            ContextKind::Work,
            &talk_link,
            None
        ),
        "talk-cloud-work-lan"
    );
    assert_eq!(
        meeting_stage_partition(
            &AccountId("stage:work".into()),
            ContextKind::Work,
            &bbb_link,
            None
        ),
        "bbb-bbb-example-org"
    );
    assert_eq!(
        stage_profile_dir_for_partition(&base, "talk-cloud-work-lan"),
        PathBuf::from("/tmp/xbabel-profiles/stage/talk-cloud-work-lan")
    );
}

#[test]
fn chromium_stage_spawn_uses_talk_partition_in_user_data_dir() {
    use xbabel_core::{ChromiumProfileLock, RecordingProcessSpawner};
    use xbabel_stage::MeetingStageController;
    use xbabel_stage::chromium::ChromiumStageController;

    let dir = tempfile::tempdir().expect("profile dir");
    let spawn = RecordingProcessSpawner::with_binary("chromium-test");
    let mut stage = ChromiumStageController::with_runtime(
        dir.path().to_path_buf(),
        std::sync::Arc::new(std::sync::Mutex::new(ChromiumProfileLock::default())),
        Box::new(spawn.clone()),
    );
    stage
        .open_stage_in_context(
            &AccountId("talk-1".into()),
            ContextKind::Work,
            &MeetingLink {
                platform: MeetingPlatform::NextcloudTalk,
                url: "https://cloud.work.lan/apps/spreed/?call=abc".into(),
            },
            None,
        )
        .expect("open talk stage");
    let recorded = spawn.commands();
    assert_eq!(recorded.len(), 1);
    let profile_arg = recorded[0]
        .args
        .iter()
        .find(|arg| arg.starts_with("--user-data-dir="))
        .expect("user-data-dir");
    assert!(
        profile_arg.contains("talk-cloud-work-lan"),
        "expected Talk partition in {profile_arg}"
    );
}

#[test]
fn chromium_stage_spawn_failure_surfaces_error() {
    use std::sync::{Arc, Mutex};

    use xbabel_core::{
        ChromiumProfileLock, ManagedProcess, ProcessCommand, ProcessSpawner, ProviderError,
    };
    use xbabel_stage::MeetingStageController;
    use xbabel_stage::chromium::ChromiumStageController;

    struct FailSpawn;

    impl ProcessSpawner for FailSpawn {
        fn chromium_binary(&self) -> Option<String> {
            Some("chromium-test".into())
        }

        fn spawn(
            &self,
            _command: &ProcessCommand,
        ) -> Result<Box<dyn ManagedProcess>, ProviderError> {
            Err(ProviderError::new("Stage spawn failed"))
        }
    }

    let dir = tempfile::tempdir().expect("profile dir");
    let mut stage = ChromiumStageController::with_runtime(
        dir.path().to_path_buf(),
        Arc::new(Mutex::new(ChromiumProfileLock::default())),
        Box::new(FailSpawn),
    );
    let err = stage
        .open_stage_in_context(
            &AccountId("talk-1".into()),
            ContextKind::Work,
            &MeetingLink {
                platform: MeetingPlatform::NextcloudTalk,
                url: "https://cloud.work.lan/call/x".into(),
            },
            None,
        )
        .expect_err("spawn must fail");
    assert!(err.to_string().contains("Stage spawn failed"));
}
