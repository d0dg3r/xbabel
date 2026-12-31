//! What a screen reader hears of the bars over a **Call**, and the state of its microphone.

use super::*;
use crate::controller::MeetingSound;
use crate::controller::call_volume::tests::hub_in_org_1_1;
use crate::spoken::heard::{heard, named};
use crate::ui_settings::connect_form_tests::shell;
use gpui::{Modifiers, Role, TestAppContext};
use xbabel_core::{CallEvent, CallHoldState, IncomingCallOffer, MeetingTimer, Participant};

fn english_calls(hub: &mut HubController) {
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("language");
    hub.set_section(HubSection::Calls);
}

/// The lines a screen reader reads by itself.
fn read_out(app: &mut TestAppContext, mut hub: HubController) -> Vec<String> {
    english_calls(&mut hub);
    let (_view, window) = shell(app, hub);
    heard(window)
        .into_iter()
        .filter(|control| control.role == Role::Status)
        .map(|control| control.name)
        .collect()
}

#[gpui::test]
fn somebody_in_the_lobby_is_read_with_name_and_state(app: &mut TestAppContext) {
    let (mut hub, org, _log) = hub_in_org_1_1();
    let bo = Participant {
        id: "8:orgid:bo".into(),
        display_name: "Bo".into(),
        email: None,
    };
    hub.apply_call_event(org, CallEvent::Lobby(vec![bo]));
    let said = read_out(app, hub);
    assert!(said.iter().any(|line| line == "Bo, Waiting"), "{said:#?}");
}

#[gpui::test]
fn the_call_on_hold_beside_the_live_one_is_read(app: &mut TestAppContext) {
    let (mut hub, org, _log) = hub_in_org_1_1();
    hub.apply_call_event(org.clone(), CallEvent::Hold(CallHoldState::Local));
    let offer = IncomingCallOffer {
        ring_id: 2,
        caller: Participant {
            id: "8:orgid:mia".into(),
            display_name: "Mia".into(),
            email: None,
        },
        conversation_id: None,
        video: false,
        is_group: false,
        subject: None,
    };
    hub.receive_incoming_call_offer(&org, offer, 10);
    hub.answer_call(&org).expect("answer");
    let said = read_out(app, hub);
    assert!(
        said.iter().any(|line| line.starts_with("On hold: Ada")),
        "{said:#?}"
    );
}

#[gpui::test]
fn the_timer_is_read(app: &mut TestAppContext) {
    let (mut hub, org, _log) = hub_in_org_1_1();
    let timer = MeetingTimer {
        running: false,
        total_ms: 300_000,
        left_ms: 300_000,
        as_of_ms: 1_800_000_000_000,
    };
    hub.apply_call_event(org, CallEvent::MeetingTimer(Some(timer)));
    let said = read_out(app, hub);
    assert!(said.iter().any(|line| line.contains("05:00")), "{said:#?}");
}

#[gpui::test]
fn where_the_sound_of_a_meeting_is_is_read(app: &mut TestAppContext) {
    let (mut hub, org, _log) = hub_in_org_1_1();
    hub.hangup_call(&org).expect("hang up");
    let link = "https://teams.microsoft.com/l/meetup-join/19%3ameeting_a%40thread.v2/0";
    hub.join_meeting_link_with(link, MeetingSound::Room, 11)
        .expect("joins");
    english_calls(&mut hub);
    let line = hub.room_sound_view().expect("line").text.to_string();
    let said = read_out(app, hub);
    assert!(said.contains(&line), "{line}: {said:#?}");
}

#[gpui::test]
fn the_microphone_is_on_until_somebody_mutes_it(app: &mut TestAppContext) {
    let (mut hub, _org, _log) = hub_in_org_1_1();
    english_calls(&mut hub);
    let (mute, unmute) = (
        hub.calls_mute_label().to_string(),
        hub.calls_unmute_label().to_string(),
    );
    let (view, window) = shell(app, hub);
    let states = |window: &mut _, name: &str| -> Vec<Option<bool>> {
        heard(window)
            .into_iter()
            .filter(|control| control.role == Role::Button && control.name == name)
            .map(|control| control.on)
            .collect()
    };
    let before = states(window, &mute);
    assert!(!before.is_empty());
    assert!(before.iter().all(|on| *on == Some(true)), "{before:?}");

    // The dock and the pill of the title bar both have the button.
    let button = named(window, &mute, Role::Button).remove(0);
    window.simulate_click(button.bounds.center(), Modifiers::default());
    view.read_with(window, |view, _| assert!(view.hub.is_call_muted()));
    let after = states(window, &unmute);
    assert!(!after.is_empty());
    assert!(after.iter().all(|on| *on == Some(false)), "{after:?}");
}
