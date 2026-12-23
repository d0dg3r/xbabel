//! The windowless Personal page plays its own end sound (`Teams_Call_Ended.mp3`) when a **Call**
//! ends, a decline included (live probe 2026-12-10). The **Hub** plays its own busy and end tone,
//! so the Personal library Session silences that one sound on its page. Org pages keep theirs.

use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use session::{
    App, BoxFuture, Diagnosis, OpenedTab, Result as SessionResult, TabChannel, Transport,
};
use xbabel_core::AccountId;
use xbabel_teams::library_sessions::TeamsLibrarySession;

/// Every CDP command a page tab received, by method and params.
type Commands = Arc<Mutex<Vec<(String, Value)>>>;

/// A browser whose app tabs record each command and answer it plainly.
struct RecordingPage {
    commands: Commands,
}

impl Transport for RecordingPage {
    fn check(&self) -> BoxFuture<'_, SessionResult<()>> {
        Box::pin(async { Ok(()) })
    }

    fn open(
        &self,
        _app: App,
        _with_events: bool,
    ) -> BoxFuture<'_, SessionResult<Option<OpenedTab>>> {
        let commands = Arc::clone(&self.commands);
        Box::pin(async move {
            let mut channel = TabChannel::new(false);
            tokio::spawn(async move {
                while let Some(command) = channel.commands.recv().await {
                    commands
                        .lock()
                        .expect("commands")
                        .push((command.method.clone(), command.params.clone()));
                    let answer = match command.method.as_str() {
                        "Page.addScriptToEvaluateOnNewDocument" => json!({"identifier": "1"}),
                        "Runtime.evaluate" => json!({"result": {"value": 1}}),
                        _ => json!({}),
                    };
                    command.respond(Ok(answer));
                }
            });
            Ok(Some((channel.control, channel.events)))
        })
    }

    fn wake(&self, _app: App) -> BoxFuture<'_, SessionResult<()>> {
        Box::pin(async { Ok(()) })
    }

    fn diagnose(&self, _: &'static [App]) -> BoxFuture<'_, SessionResult<Diagnosis>> {
        Box::pin(async { Ok(Diagnosis::default()) })
    }
}

/// The sources the tab got as scripts for every new document.
fn document_scripts(commands: &Commands) -> Vec<String> {
    commands
        .lock()
        .expect("commands")
        .iter()
        .filter(|(method, _)| method == "Page.addScriptToEvaluateOnNewDocument")
        .filter_map(|(_, params)| params["source"].as_str().map(str::to_owned))
        .collect()
}

#[tokio::test]
async fn a_personal_session_silences_the_page_end_sound_for_every_document() {
    let commands = Commands::default();
    let library = TeamsLibrarySession::connect_personal_with_transport(
        AccountId("teams:personal:1".into()),
        Arc::new(RecordingPage {
            commands: Arc::clone(&commands),
        }),
    )
    .await
    .expect("personal session");

    library
        .session()
        .run_page_script(App::Personal, "return 1;", &json!({}), false)
        .await
        .expect("page script");

    let scripts = document_scripts(&commands);
    assert_eq!(scripts.len(), 1, "one document script, got {scripts:?}");
    let script = &scripts[0];
    assert!(
        script.contains("Teams_Call_Ended.mp3"),
        "the script names the page's end sound, got {script}"
    );
    assert!(
        !script.contains("cookie") && !script.contains("Storage") && !script.contains("token"),
        "the script reads no cookies, storage or tokens, got {script}"
    );
}

#[tokio::test]
async fn an_org_session_leaves_its_page_sounds_alone() {
    let commands = Commands::default();
    let page: Arc<dyn Transport> = Arc::new(RecordingPage {
        commands: Arc::clone(&commands),
    });
    let library = TeamsLibrarySession::connect_org_with_transports(
        AccountId("teams:org:1".into()),
        Arc::clone(&page),
        page,
    )
    .await
    .expect("org session");

    library
        .session()
        .run_page_script(App::Teams, "return 1;", &json!({}), false)
        .await
        .expect("page script");

    assert!(
        document_scripts(&commands).is_empty(),
        "an Org page gets no document script"
    );
}
