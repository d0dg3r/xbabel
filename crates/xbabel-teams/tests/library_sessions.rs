//! Dual Org + Personal library Sessions without a browser or tokens on disk.

use std::sync::Arc;

use session::{App, BoxFuture, Diagnosis, OpenedTab, Result as SessionResult, Transport};
use xbabel_core::AccountId;
use xbabel_teams::{TeamsAccountKind, library_sessions::TeamsLibrarySessions};

struct FakeTransport;

impl Transport for FakeTransport {
    fn check(&self) -> BoxFuture<'_, SessionResult<()>> {
        Box::pin(async { Ok(()) })
    }

    fn open(&self, _app: App, _with_events: bool) -> BoxFuture<'_, SessionResult<Option<OpenedTab>>> {
        Box::pin(async { Ok(None) })
    }

    fn wake(&self, _app: App) -> BoxFuture<'_, SessionResult<()>> {
        Box::pin(async { Ok(()) })
    }

    fn diagnose(&self) -> BoxFuture<'_, SessionResult<Diagnosis>> {
        Box::pin(async { Ok(Diagnosis::default()) })
    }
}

#[tokio::test]
async fn holds_org_and_personal_library_sessions_at_once() {
    let sessions = TeamsLibrarySessions::connect_with_transports(
        AccountId("teams-org".into()),
        Arc::new(FakeTransport),
        AccountId("teams-personal".into()),
        Arc::new(FakeTransport),
    )
    .await
    .expect("both library Sessions should open on fake transports");

    assert_eq!(sessions.org().account_id(), &AccountId("teams-org".into()));
    assert_eq!(sessions.org().kind(), TeamsAccountKind::Org);
    assert_eq!(
        sessions.personal().account_id(),
        &AccountId("teams-personal".into())
    );
    assert_eq!(sessions.personal().kind(), TeamsAccountKind::Personal);
}

#[test]
fn wires_session_chatsvc_and_calling_into_the_provider() {
    // Name a public item from each rusty-teams crate so the pin stays linked.
    let session_name =
        std::any::type_name::<xbabel_teams::rusty_teams_libs::session::Session>();
    let chatsvc_name =
        std::any::type_name::<xbabel_teams::rusty_teams_libs::chatsvc::personal::PersonalPerson>();
    let calling_name =
        std::any::type_name::<xbabel_teams::rusty_teams_libs::calling::CallEngine>();
    assert!(session_name.contains("Session"));
    assert!(chatsvc_name.contains("PersonalPerson"));
    assert!(calling_name.contains("CallEngine"));
}
