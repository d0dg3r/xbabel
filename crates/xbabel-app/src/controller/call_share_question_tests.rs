use std::cell::RefCell;
use std::rc::Rc;

use super::*;
use xbabel_core::{
    CallEvent, CallState, ChatLine, ContextKind, ConversationKind, ConversationSummary,
    ProviderKind,
};
use xbabel_store::{AccountConfig, HubConfig, SqliteHubStore};
use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
use xbabel_teams::org_chat::TeamsOrgLibraryChat;

fn hub_in_org_call() -> (HubController, AccountId, Rc<RefCell<Vec<String>>>) {
    let org = AccountId("teams-org".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: org.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_org_library_chat(
        TeamsOrgLibraryChat::connected(
            org.clone(),
            vec![ConversationSummary {
                id: "19:ada_me@unq.gbl.spaces".into(),
                account_id: org.clone(),
                context: ContextKind::Work,
                kind: ConversationKind::Direct,
                title: "Ada".into(),
                unread_count: 0,
                latest_line: "hi".into(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            }],
        )
        .with_conversation_messages(
            "19:ada_me@unq.gbl.spaces",
            vec![ChatLine::plain("1000", "hi")],
            1000,
        ),
    );
    let log = Rc::new(RefCell::new(Vec::new()));
    hub.attach_org_library_call(TeamsOrgLibraryCall::connected(
        org.clone(),
        FakeOrgCallTransport::recording(Rc::clone(&log)),
    ));
    hub.refresh_live_inbox();
    hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");
    (hub, org, log)
}

const ADA: &str = "8:orgid:ada";

fn ada_presents(hub: &mut HubController, org: &AccountId) {
    let ada = xbabel_core::Participant {
        id: ADA.into(),
        display_name: "Ada Lovelace".into(),
        email: None,
    };
    hub.apply_call_event(
        org.clone(),
        CallEvent::Media(xbabel_core::CallMediaSurface {
            tiles: vec![xbabel_core::CallTile { participant: ada }],
            shared_screen: None,
        }),
    );
    hub.apply_call_event(org.clone(), CallEvent::ScreenShare(Some(ADA.into())));
}

fn terminal() -> ShareSource {
    ShareSource {
        id: 42,
        kind: ShareKind::Window,
        title: "Terminal".into(),
    }
}

fn share_starts(log: &Rc<RefCell<Vec<String>>>) -> Vec<String> {
    let log = log.borrow();
    log.iter()
        .filter(|line| line.starts_with("start_"))
        .cloned()
        .collect()
}

#[test]
fn a_share_while_somebody_presents_asks_before_it_starts() {
    let (mut hub, org, log) = hub_in_org_call();
    ada_presents(&mut hub, &org);

    hub.start_screen_share_source(&org, terminal()).unwrap();

    assert!(share_starts(&log).is_empty(), "Ada still presents");
    let question = hub.call_share_question_view().expect("the question");
    assert_eq!(
        question.detail,
        "Ada Lovelace präsentiert gerade. Wenn du jetzt teilst, endet diese Präsentation."
    );
    assert_eq!(question.confirm_label, "Stattdessen präsentieren");
    assert_eq!(question.cancel_label, "Abbrechen");

    hub.confirm_call_share_question().unwrap();
    assert_eq!(share_starts(&log), ["start_share:42:Terminal"]);
    assert_eq!(hub.call_share_question_view(), None);
}

#[test]
fn cancelling_the_question_leaves_the_presentation_alone() {
    let (mut hub, org, log) = hub_in_org_call();
    ada_presents(&mut hub, &org);
    hub.start_portal_screen_share(&org, ShareKind::Screen)
        .unwrap();
    assert!(hub.call_share_question_view().is_some());

    hub.cancel_call_share_question();

    assert_eq!(hub.call_share_question_view(), None);
    hub.confirm_call_share_question().unwrap();
    assert!(share_starts(&log).is_empty());
}

#[test]
fn a_question_about_a_presentation_that_ended_goes_away() {
    let (mut hub, org, log) = hub_in_org_call();
    ada_presents(&mut hub, &org);
    hub.start_screen_share_source(&org, terminal()).unwrap();
    assert!(hub.call_share_question_view().is_some());

    hub.apply_call_event(
        org.clone(),
        CallEvent::ScreenShare(Some("8:orgid:bob".into())),
    );
    assert_eq!(
        hub.call_share_question_view(),
        None,
        "Bob was never asked about"
    );
    hub.confirm_call_share_question().unwrap();
    assert!(share_starts(&log).is_empty());

    hub.start_screen_share_source(&org, terminal()).unwrap();
    let question = hub.call_share_question_view().expect("the question");
    assert!(question.detail.starts_with("Jemand präsentiert gerade."));
    hub.apply_call_event(org, CallEvent::State(CallState::Ended));
    assert_eq!(hub.call_share_question_view(), None, "the Call is over");
}

#[test]
fn a_share_starts_at_once_when_nobody_presents_or_only_the_source_changes() {
    let (mut hub, org, log) = hub_in_org_call();
    hub.start_screen_share_source(&org, terminal()).unwrap();
    assert_eq!(share_starts(&log), ["start_share:42:Terminal"]);
    assert_eq!(hub.call_share_question_view(), None);

    ada_presents(&mut hub, &org);
    hub.apply_call_event(org.clone(), CallEvent::LocalShare(Some("Terminal".into())));
    hub.start_screen_share_source(&org, terminal()).unwrap();
    assert_eq!(share_starts(&log).len(), 2, "we already present");
    assert_eq!(hub.call_share_question_view(), None);
}

#[test]
fn the_cockpit_draws_the_question_and_answers_it_through_the_hub() {
    let bar = include_str!("../ui_call_cockpit/share_question_bar.rs");
    assert!(bar.contains("call_share_question_view()"));
    assert!(bar.contains("confirm_call_share_question()"));
    assert!(bar.contains("cancel_call_share_question()"));
    let cockpit = include_str!("../ui_call_cockpit/media.rs");
    assert!(cockpit.contains("render_call_share_question_bar("));
}

fn presented(title: &str, whiteboard: bool, presenter: Option<&str>) -> CallEvent {
    CallEvent::PresentedContent(Some(xbabel_core::PresentedContent {
        presenter: presenter.map(str::to_owned),
        title: title.into(),
        whiteboard,
    }))
}

#[test]
fn a_share_asks_before_it_ends_a_whiteboard_or_a_presented_file() {
    let (mut hub, org, log) = hub_in_org_call();
    ada_presents(&mut hub, &org);
    hub.apply_call_event(org.clone(), CallEvent::ScreenShare(None));
    for (event, german, english) in [
        (
            presented("Board", true, Some(ADA)),
            "Ada Lovelace zeigt gerade ein Whiteboard. Wenn du jetzt teilst, endet das.",
            "Ada Lovelace is showing a whiteboard. If you share now, that ends.",
        ),
        (
            presented("plan.pptx", false, None),
            "Jemand zeigt gerade «plan.pptx». Wenn du jetzt teilst, endet das.",
            "Somebody is showing “plan.pptx”. If you share now, that ends.",
        ),
    ] {
        hub.apply_call_event(org.clone(), event);
        hub.start_screen_share_source(&org, terminal()).unwrap();

        assert!(share_starts(&log).is_empty());
        for (language, line) in [
            (InterfaceLanguage::English, english),
            (InterfaceLanguage::German, german),
        ] {
            hub.interface_language = language;
            let question = hub.call_share_question_view().expect("the question");
            assert_eq!(question.detail, line);
        }
    }

    hub.confirm_call_share_question().unwrap();
    assert_eq!(share_starts(&log), ["start_share:42:Terminal"]);
}

#[test]
fn a_question_about_a_whiteboard_goes_when_the_whiteboard_does() {
    let (mut hub, org, log) = hub_in_org_call();
    hub.apply_call_event(org.clone(), presented("Board", true, Some(ADA)));
    hub.start_screen_share_source(&org, terminal()).unwrap();
    assert!(hub.call_share_question_view().is_some());

    hub.apply_call_event(org.clone(), CallEvent::PresentedContent(None));
    assert_eq!(hub.call_share_question_view(), None);

    hub.start_screen_share_source(&org, terminal()).unwrap();
    assert_eq!(share_starts(&log), ["start_share:42:Terminal"]);
}

#[test]
fn a_whiteboard_of_the_call_before_asks_nothing() {
    let (mut hub, org, log) = hub_in_org_call();
    hub.apply_call_event(org.clone(), presented("Board", true, Some(ADA)));
    hub.hangup_call(&org).expect("hangup");
    hub.place_call("19:ada_me@unq.gbl.spaces").expect("call");

    hub.start_screen_share_source(&org, terminal()).unwrap();

    assert_eq!(share_starts(&log), ["start_share:42:Terminal"]);
}
