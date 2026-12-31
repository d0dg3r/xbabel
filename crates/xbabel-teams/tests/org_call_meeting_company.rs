//! Whether somebody else is in the meeting (hub-upstream-ui-ports 29).

use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc;
use xbabel_core::{CallCommand, CallEvent, CallStartMedia, CallTarget, Participant};
use xbabel_teams::org_call::{OrgCallEnginePort, spawn_org_call_bridge};
use xbabel_teams::teams_engine::calling::{
    AcceptMode, CallControl, CallHandle, CallSpec, CallUpdate, RosterEntry, call_channel,
};

struct Engine(Arc<Mutex<Option<CallControl>>>);

impl OrgCallEnginePort for Engine {
    fn start_call(&self, _: CallSpec, _: bool) -> CallHandle {
        let (handle, control) = call_channel();
        *self.0.lock().unwrap() = Some(control);
        handle
    }

    fn accept_ring(
        &self,
        _: u64,
        _: AcceptMode,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Option<CallHandle>> + Send + '_>> {
        unreachable!("these tests dial")
    }

    fn decline_ring(&self, _: u64) {}

    fn stop(&self) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + '_>> {
        Box::pin(async {})
    }

    fn own_mri(&self) -> Option<String> {
        Some("8:orgid:me".into())
    }
}

/// What the **Hub** hears about others in a **Call** to `target` with these rosters.
async fn heard(target: CallTarget, rosters: Vec<Vec<RosterEntry>>) -> Vec<bool> {
    let call = Arc::default();
    let (_engine_tx, engine_rx) = mpsc::unbounded_channel();
    let (event_tx, mut events) = mpsc::unbounded_channel();
    let engine = Engine(Arc::clone(&call));
    let commands = spawn_org_call_bridge(engine, engine_rx, event_tx, Default::default());
    let media = CallStartMedia::Audio;
    commands.send(CallCommand::Dial { target, media }).unwrap();
    while call.lock().unwrap().is_none() {
        tokio::task::yield_now().await;
    }
    for roster in rosters {
        let call = call.lock().unwrap();
        call.as_ref().unwrap().send(CallUpdate::Roster(roster));
    }
    let mut heard = Vec::new();
    let quiet = Duration::from_millis(100);
    while let Ok(Some(event)) = tokio::time::timeout(quiet, events.recv()).await {
        if let CallEvent::OthersInMeeting(others) = event {
            heard.push(others);
        }
    }
    heard
}

fn person(mri: &str, in_lobby: bool) -> RosterEntry {
    RosterEntry {
        mri: mri.into(),
        in_lobby,
        ..RosterEntry::default()
    }
}

#[tokio::test]
async fn myself_the_recorder_and_somebody_in_the_lobby_are_no_company() {
    let meeting = CallTarget::Meeting {
        url: "https://teams.microsoft.com/l/meetup-join/19%3ameeting_abc%40thread.v2/0?context=%7B%22Tid%22%3A%22tenant-1%22%2C%22Oid%22%3A%22org-1%22%7D".into(),
        conversation_id: Some("19:meeting_abc@thread.v2".into()),
        tenant_id: Some("tenant-1".into()),
        organizer_id: Some("org-1".into()),
        meeting_data_json: None,
        message_id: None,
    };
    let me = || person("8:orgid:me", false);
    let alone = vec![
        me(),
        person("28:recorder", false),
        person("8:orgid:bo", true),
    ];
    let with_bo = vec![me(), person("8:orgid:bo", false)];
    assert_eq!(
        heard(meeting, vec![alone, with_bo, vec![me()]]).await,
        [false, true, false]
    );
}

#[tokio::test]
async fn a_call_to_people_says_nothing_about_company() {
    let people = CallTarget::People {
        conversation_id: "19:ada_me@unq.gbl.spaces".into(),
        callees: vec![Participant {
            id: "8:orgid:ada".into(),
            display_name: "Ada".into(),
            email: None,
        }],
    };
    assert_eq!(
        heard(people, vec![vec![person("8:orgid:me", false)]]).await,
        Vec::<bool>::new()
    );
}
