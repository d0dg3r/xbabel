//! The camera of a **DeviceCheck** on its way into a **Call**, at the **Hub** seam.

use std::cell::RefCell;
use std::rc::Rc;

use crate::controller::call_volume::tests::hub_in_org_1_1;
use crate::controller::{
    ComputerCallDeviceList, ComputerCallDeviceSource, HubCallDeviceRole, HubController,
};
use xbabel_core::{
    AccountId, AudioDevice, CallEndKind, CallEvent, CallStartMedia, CameraDevice, DeviceChoice,
    IncomingCallOffer, Participant,
};

const ADA: &str = "19:ada_me@unq.gbl.spaces";

/// A computer that notes what happens to the camera.
struct CameraComputer(Rc<RefCell<Vec<String>>>);

impl CameraComputer {
    fn note(&self, line: &str) {
        self.0.borrow_mut().push(line.into());
    }
}

impl ComputerCallDeviceSource for CameraComputer {
    fn list(&mut self) -> ComputerCallDeviceList {
        let audio = |key: &str| AudioDevice {
            index: 1,
            key: key.into(),
            name: key.into(),
        };
        ComputerCallDeviceList {
            microphones: vec![audio("mic")],
            monitors_of_outputs: Vec::new(),
            speakers: vec![audio("spk")],
            cameras: vec![CameraDevice {
                key: "v4l2_input.front".into(),
                name: "Front".into(),
            }],
        }
    }

    fn open_role(&mut self, role: HubCallDeviceRole, _: DeviceChoice) {
        if role == HubCallDeviceRole::Camera {
            self.note("camera on");
        }
    }

    fn release_check(&mut self) {
        self.note("all off");
    }

    fn keep_check_camera(&mut self) {
        self.note("sound off");
    }

    fn hand_over_check_camera(&mut self) {
        self.note("camera to the call");
    }

    fn call_camera(&self, choice: DeviceChoice) -> DeviceChoice {
        match choice {
            DeviceChoice::Device(key) if key == "v4l2_input.front" => {
                DeviceChoice::Device("2".into())
            }
            other => other,
        }
    }
}

type Log = Rc<RefCell<Vec<String>>>;

/// A **Hub** whose **DeviceCheck** runs on the saved camera. Returns its computer and engine log.
fn checking_hub() -> (HubController, AccountId, Log, Log) {
    let (mut hub, org, engine) = hub_in_org_1_1();
    hub.hangup_call(&org).expect("hang up");
    let computer = Log::default();
    hub.install_computer_call_devices(Box::new(CameraComputer(Rc::clone(&computer))));
    hub.refresh_hub_call_devices().expect("list");
    hub.set_hub_call_camera(DeviceChoice::Device("v4l2_input.front".into()))
        .expect("save");
    hub.start_device_check();
    computer.borrow_mut().retain(|line| line == "camera on");
    assert_eq!(*computer.borrow(), ["camera on"]);
    computer.borrow_mut().clear();
    engine.borrow_mut().clear();
    (hub, org, computer, engine)
}

fn ring(hub: &mut HubController, org: &AccountId) {
    let offer = IncomingCallOffer {
        ring_id: 7,
        caller: Participant {
            id: "ada".into(),
            display_name: "Ada".into(),
            email: None,
        },
        conversation_id: None,
        video: true,
        is_group: false,
        subject: None,
    };
    // Outside **QuietHours**, so the ringtone needs the speaker.
    hub.receive_incoming_call_offer(org, offer, 10);
}

#[test]
fn a_video_call_dialled_during_the_check_takes_its_camera() {
    let (mut hub, _, computer, engine) = checking_hub();
    hub.place_call_with_media(ADA, CallStartMedia::Video)
        .expect("call");
    assert_eq!(*computer.borrow(), ["camera to the call"]);
    assert!(!hub.device_check().running);
    // The **Call** is told the saved camera by the key it knows, so it does not open another one.
    let chosen: Vec<_> = engine.borrow().clone();
    assert!(
        chosen.iter().any(|line| line == "select_camera:2"),
        "{chosen:?}"
    );
}

#[test]
fn a_call_without_video_ends_the_check_and_its_camera() {
    let (mut hub, _, computer, _) = checking_hub();
    hub.place_call(ADA).expect("call");
    assert_eq!(*computer.borrow(), ["all off"]);
}

#[test]
fn the_camera_of_the_check_waits_while_a_call_rings() {
    let (mut hub, org, computer, _) = checking_hub();
    ring(&mut hub, &org);
    assert_eq!(*computer.borrow(), ["sound off"]);
    assert!(!hub.device_check().running);

    let _ = hub.answer_call_with_media(&org, CallStartMedia::Video);
    assert_eq!(computer.borrow()[1], "camera to the call");
}

#[test]
fn a_ring_answered_without_video_or_ended_switches_the_waiting_camera_off() {
    let (mut hub, org, computer, _) = checking_hub();
    ring(&mut hub, &org);
    let _ = hub.answer_call_with_media(&org, CallStartMedia::Audio);
    assert_eq!(computer.borrow()[..2], ["sound off", "all off"]);

    let (mut hub, org, computer, _) = checking_hub();
    ring(&mut hub, &org);
    hub.apply_call_event(
        org,
        CallEvent::RingEnded {
            ring_id: 7,
            kind: CallEndKind::Cancelled,
            answered_by: None,
        },
    );
    assert_eq!(*computer.borrow(), ["sound off", "all off"]);
}
