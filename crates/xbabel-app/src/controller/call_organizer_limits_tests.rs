use crate::controller::HubController;
use crate::controller::call_volume::tests::hub_in_org_1_1;
use xbabel_core::{AccountId, CallEvent, CallState, InterfaceLanguage, TurnedOffForMe};

fn tell(hub: &mut HubController, org: &AccountId, microphone: bool, camera: bool) {
    let off = TurnedOffForMe { microphone, camera };
    hub.apply_call_event(org.clone(), CallEvent::TurnedOffForMe(off));
}

fn notice(hub: &HubController) -> Option<String> {
    hub.call_notice_view().map(|view| view.text)
}

#[test]
fn a_microphone_the_organizer_turned_off_is_muted_and_stays_so() {
    let (mut hub, org, _) = hub_in_org_1_1();
    assert!(!hub.is_call_muted());
    tell(&mut hub, &org, true, false);
    assert!(hub.is_call_muted());
    let line = "Der Organisator hat dein Mikrofon ausgeschaltet. Du kannst es nicht einschalten.";
    assert_eq!(notice(&hub).as_deref(), Some(line));
    let label = "Mikrofon vom Organisator ausgeschaltet";
    assert_eq!(hub.call_mute_toggle_label(), label);

    // The button does not unmute, and says why again.
    hub.dismiss_call_notice();
    hub.toggle_mute(&org).expect("nothing to do");
    assert!(hub.is_call_muted());
    assert_eq!(notice(&hub).as_deref(), Some(line));

    // Speaking into it does not lead to «you are muted», which sounds as if unmuting helped.
    let speaking = "calls.notice.speaking_while_muted".to_owned();
    hub.apply_call_event(org.clone(), CallEvent::Notice(speaking));
    assert_eq!(notice(&hub).as_deref(), Some(line));
}

#[test]
fn an_allowed_microphone_stays_muted_until_the_user_unmutes() {
    let (mut hub, org, _) = hub_in_org_1_1();
    tell(&mut hub, &org, true, false);
    tell(&mut hub, &org, false, false);
    assert!(hub.is_call_muted());
    let line = "Du darfst wieder sprechen. Dein Mikrofon ist noch stumm.";
    assert_eq!(notice(&hub).as_deref(), Some(line));
    assert_eq!(hub.call_mute_toggle_label(), "Stumm aufheben");

    hub.toggle_mute(&org).expect("unmute");
    assert!(!hub.is_call_muted());
    assert_eq!(notice(&hub), None);
}

#[test]
fn a_camera_the_organizer_turned_off_stops_and_does_not_start() {
    let (mut hub, org, _) = hub_in_org_1_1();
    hub.set_call_camera(&org, true).expect("camera");
    tell(&mut hub, &org, false, true);
    assert!(!hub.active_call_camera());
    assert!(!hub.is_call_muted());

    hub.dismiss_call_notice();
    hub.toggle_camera(&org).expect("nothing to do");
    assert!(!hub.active_call_camera());
    hub.interface_language = InterfaceLanguage::English;
    let line = "The organizer turned off your camera. You cannot turn it on.";
    assert_eq!(notice(&hub).as_deref(), Some(line));
    let label = "Camera turned off by the organizer";
    assert_eq!(hub.call_camera_toggle_label(), label);

    tell(&mut hub, &org, false, false);
    assert!(!hub.active_call_camera());
    let line = "You can use your camera again. It is still off.";
    assert_eq!(notice(&hub).as_deref(), Some(line));
    hub.toggle_camera(&org).expect("camera");
    assert!(hub.active_call_camera());
}

#[test]
fn the_limits_end_with_the_call() {
    let (mut hub, org, _) = hub_in_org_1_1();
    tell(&mut hub, &org, true, true);
    hub.apply_call_event(org.clone(), CallEvent::State(CallState::Ended));
    assert_eq!(hub.turned_off_for_me(&org), TurnedOffForMe::default());
    assert_eq!(notice(&hub), None);
}
