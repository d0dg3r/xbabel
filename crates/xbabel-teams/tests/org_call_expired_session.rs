//! An expired Teams Org **Session** from the call engine asks the **Hub** to sign in.

use xbabel_teams::org_call::org_call_start_error;
use xbabel_teams::teams_engine::calling::Error as CallingError;
use xbabel_teams::teams_engine::session::Error as SessionError;

#[test]
fn an_expired_session_from_the_call_engine_maps_to_the_hub_sign_in_request() {
    let error = CallingError::Session(SessionError::NoFreshToken {
        scope: "https://ic3.teams.office.com/Teams.AccessAsUser.All".into(),
        detail: " (token refresh failed in teams: interaction_required: Teams web asks to sign in again)"
            .into(),
    });
    let mapped = org_call_start_error(error);
    assert!(
        mapped.message.contains("no fresh token"),
        "Hub sign-in request keys on a missing token, got {}",
        mapped.message
    );
    assert!(
        mapped.message.contains("Teams web asks to sign in again"),
        "Hub sign-in request keys on Teams web asking to sign in, got {}",
        mapped.message
    );
    assert!(
        !mapped.message.contains("Trouter socket never announced"),
        "expired Session must not be reported as a connection error, got {}",
        mapped.message
    );
}
