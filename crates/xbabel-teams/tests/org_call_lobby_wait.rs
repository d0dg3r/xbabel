//! This **Account** waiting in a Teams Org **Lobby** (teams-org-call-surfaces 02).

use xbabel_core::CallEvent;
use xbabel_teams::org_call::map_call_update;
use xbabel_teams::teams_engine::calling::CallUpdate;

#[test]
fn engine_self_lobby_wait_becomes_a_hub_call_event() {
    assert_eq!(
        map_call_update(CallUpdate::Lobby(true)),
        vec![CallEvent::LobbyWait(true)]
    );
}

#[test]
fn engine_self_lobby_admit_becomes_a_hub_call_event() {
    assert_eq!(
        map_call_update(CallUpdate::Lobby(false)),
        vec![CallEvent::LobbyWait(false)]
    );
}

#[test]
fn admit_failed_notice_reaches_the_hub() {
    assert_eq!(
        map_call_update(CallUpdate::Notice("calls.notice.admit_failed".into())),
        vec![CallEvent::Notice("calls.notice.admit_failed".into())]
    );
}

#[test]
fn admit_all_failed_notice_reaches_the_hub() {
    assert_eq!(
        map_call_update(CallUpdate::Notice("calls.notice.admit_all_failed".into())),
        vec![CallEvent::Notice("calls.notice.admit_all_failed".into())]
    );
}
