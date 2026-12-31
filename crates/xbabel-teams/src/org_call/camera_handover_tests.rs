use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};

use calling::running_camera::FakeCamera;
use tokio::sync::mpsc;
use xbabel_core::{CallCommand, CallTarget};

use super::super::spawn_org_call_bridge;
use super::*;

type Answered<'a> = Pin<Box<dyn Future<Output = Option<calling::CallHandle>> + Send + 'a>>;

/// An engine that notes how each **Call** starts and keeps the camera it is given.
#[derive(Clone)]
struct Engine {
    log: mpsc::UnboundedSender<String>,
    camera: Arc<Mutex<Option<RunningCamera>>>,
}

impl Engine {
    fn note(&self, line: &str) -> calling::CallHandle {
        self.log.send(line.into()).unwrap();
        calling::call_channel().0
    }
}

impl OrgCallEnginePort for Engine {
    fn start_call(&self, _: calling::CallSpec, camera: bool) -> calling::CallHandle {
        self.note(&format!("dial, own camera {camera}"))
    }

    fn accept_ring(&self, _: u64, mode: calling::AcceptMode) -> Answered<'_> {
        let handle = self.note(&format!("answer {mode:?}"));
        Box::pin(async move { Some(handle) })
    }

    fn start_call_with_camera(
        &self,
        _: calling::CallSpec,
        camera: RunningCamera,
    ) -> calling::CallHandle {
        *self.camera.lock().unwrap() = Some(camera);
        self.note("dial, camera of the check")
    }

    fn accept_ring_with_camera(&self, _: u64, camera: RunningCamera) -> Answered<'_> {
        *self.camera.lock().unwrap() = Some(camera);
        let handle = self.note("answer, camera of the check");
        Box::pin(async move { Some(handle) })
    }

    fn set_default_camera(&self, camera: calling::DeviceChoice) {
        self.log.send(format!("default {camera:?}")).unwrap();
    }

    fn decline_ring(&self, _: u64) {}

    fn stop(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        Box::pin(async {})
    }
}

fn dial(media: CallStartMedia) -> CallCommand {
    CallCommand::Dial {
        target: CallTarget::People {
            conversation_id: "19:ada_me@unq.gbl.spaces".into(),
            callees: vec![xbabel_core::Participant {
                id: "ada".into(),
                display_name: "Ada".into(),
                email: None,
            }],
        },
        media,
    }
}

fn answer(media: CallStartMedia) -> CallCommand {
    CallCommand::Answer { ring_id: 7, media }
}

fn waiting_camera(handover: &CameraHandover) -> Arc<AtomicBool> {
    let closed = Arc::new(AtomicBool::new(false));
    let note = Arc::clone(&closed);
    let (_, camera) = FakeCamera::open(move || note.store(true, Ordering::SeqCst), |_| {});
    handover.offer(CheckCamera {
        choice: calling::DeviceChoice::Device("2".into()),
        camera,
    });
    closed
}

/// What the engine hears of `command` while a camera waits, and whether that camera went off.
async fn start(command: CallCommand) -> (Vec<String>, bool) {
    let handover = CameraHandover::default();
    let closed = waiting_camera(&handover);
    let (log, mut heard) = mpsc::unbounded_channel();
    let engine = Engine {
        log,
        camera: Arc::default(),
    };
    let kept = Arc::clone(&engine.camera);
    let (_engine_events, received) = mpsc::unbounded_channel();
    let commands = spawn_org_call_bridge(
        engine,
        received,
        mpsc::unbounded_channel().0,
        handover.clone(),
    );
    commands.send(command).unwrap();
    let mut lines = vec![heard.recv().await.unwrap()];
    if lines[0].starts_with("default") {
        lines.push(heard.recv().await.unwrap());
    }
    assert!(handover.0.lock().unwrap().is_none());
    let off = closed.load(Ordering::SeqCst);
    drop(kept);
    (lines, off)
}

#[tokio::test]
async fn a_call_with_video_goes_on_with_the_camera_of_the_check() {
    let default = "default Device(\"2\")";
    let (heard, off) = start(dial(CallStartMedia::Video)).await;
    assert_eq!(heard, [default, "dial, camera of the check"]);
    assert!(!off);

    let (heard, off) = start(answer(CallStartMedia::Video)).await;
    assert_eq!(heard, [default, "answer, camera of the check"]);
    assert!(!off);
}

#[tokio::test]
async fn a_call_without_video_switches_the_waiting_camera_off() {
    assert_eq!(
        start(dial(CallStartMedia::Audio)).await,
        (vec!["dial, own camera false".into()], true)
    );
    assert_eq!(
        start(answer(CallStartMedia::Audio)).await,
        (vec!["answer Audio".into()], true)
    );
}

#[test]
fn a_camera_no_call_took_goes_off() {
    let handover = CameraHandover::default();
    let closed = waiting_camera(&handover);
    assert!(!closed.load(Ordering::SeqCst));
    handover.withdraw();
    assert!(closed.load(Ordering::SeqCst));
}
