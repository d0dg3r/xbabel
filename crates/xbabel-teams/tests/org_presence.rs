//! Org Account and Participant Presence from chatsvc — no browser, no tokens on disk.

use chatsvc::Result as ChatResult;
use chatsvc::cards::CardTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Request, Scope};
use xbabel_core::{AccountId, PresenceProvider, PresenceStatus, SessionHealth};
use xbabel_teams::org_presence::TeamsOrgLibraryPresence;

struct Canned {
    body: Value,
}

impl CardTransport for &Canned {
    async fn send(&self, _request: Request, _scope: Scope) -> ChatResult<ApiResponse> {
        Ok(ApiResponse {
            status: 200,
            body: self.body.clone(),
            retry_after: None,
        })
    }
}

#[tokio::test]
async fn org_account_presence_from_chatsvc_while_session_up() {
    let transport = Canned {
        body: json!([{
            "mri": "8:orgid:me-guid",
            "presence": {"availability": "Available", "activity": "Available"}
        }]),
    };

    let provider = TeamsOrgLibraryPresence::fetch_account_with_transport(
        &transport,
        AccountId("teams-org".into()),
        "me-guid",
    )
    .await
    .expect("Org Account Presence should succeed on a fake CardTransport");

    assert_eq!(provider.account_id(), &AccountId("teams-org".into()));
    assert_eq!(provider.session_health(), SessionHealth::Connected);
    assert_eq!(
        provider.current_presence().expect("live Account Presence"),
        PresenceStatus::Available
    );
}

#[tokio::test]
async fn org_participant_presence_from_chatsvc_while_session_up() {
    let transport = Canned {
        body: json!([{
            "mri": "8:orgid:ada-guid",
            "presence": {"availability": "Busy", "activity": "Busy"}
        }]),
    };

    let mut provider = TeamsOrgLibraryPresence::connected(
        AccountId("teams-org".into()),
        PresenceStatus::Available,
    );
    provider
        .fetch_participant_with_transport(&transport, "ada-guid")
        .await
        .expect("Participant Presence should succeed on a fake CardTransport");

    assert_eq!(provider.session_health(), SessionHealth::Connected);
    assert_eq!(
        provider
            .presence_for_participant("ada-guid")
            .expect("live Participant Presence"),
        PresenceStatus::Busy
    );
}

#[tokio::test]
async fn keeps_last_cached_account_presence_when_session_is_down() {
    let transport = Canned {
        body: json!([{
            "mri": "8:orgid:me-guid",
            "presence": {"availability": "Away", "activity": "Away"}
        }]),
    };

    let mut provider = TeamsOrgLibraryPresence::fetch_account_with_transport(
        &transport,
        AccountId("teams-org".into()),
        "me-guid",
    )
    .await
    .expect("fetch Account Presence");

    provider.mark_session_down();

    assert_eq!(provider.session_health(), SessionHealth::Offline);
    assert_eq!(
        provider
            .current_presence()
            .expect("cached Account Presence"),
        PresenceStatus::Away
    );
}

#[tokio::test]
async fn keeps_last_cached_participant_presence_when_session_is_down() {
    let mut provider = TeamsOrgLibraryPresence::connected(
        AccountId("teams-org".into()),
        PresenceStatus::Available,
    );
    provider
        .fetch_participant_with_transport(
            &Canned {
                body: json!([{
                    "mri": "8:orgid:ada-guid",
                    "presence": {"availability": "Busy", "activity": "Busy"}
                }]),
            },
            "ada-guid",
        )
        .await
        .expect("fetch Participant Presence");

    provider.mark_session_down();

    assert_eq!(provider.session_health(), SessionHealth::Offline);
    assert_eq!(
        provider
            .presence_for_participant("ada-guid")
            .expect("cached Participant Presence"),
        PresenceStatus::Busy
    );
}

#[tokio::test]
async fn opening_a_direct_looks_up_presence_for_the_participant_id_not_the_mail() {
    use std::sync::Mutex;

    struct Recording {
        seen: Mutex<Vec<Request>>,
    }

    impl CardTransport for &Recording {
        async fn send(&self, request: Request, _scope: Scope) -> ChatResult<ApiResponse> {
            self.seen.lock().expect("seen").push(request.clone());
            Ok(ApiResponse {
                status: 200,
                body: json!([{
                    "mri": "8:orgid:ada-guid",
                    "presence": {"availability": "Busy", "activity": "Busy"}
                }]),
                retry_after: None,
            })
        }
    }

    let transport = Recording {
        seen: Mutex::new(Vec::new()),
    };
    let mut provider = TeamsOrgLibraryPresence::connected(
        AccountId("teams-org".into()),
        PresenceStatus::Available,
    );
    provider
        .lookup_open_direct(&transport, "ada-guid")
        .await
        .expect("lookup");

    let body = transport
        .seen
        .lock()
        .expect("seen")
        .iter()
        .filter_map(|request| request.body.clone())
        .map(|body| body.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(body.contains("8:orgid:ada-guid"), "{body}");
    assert!(!body.contains("joe@example.net"), "{body}");
    assert_eq!(
        provider
            .presence_for_participant("ada-guid")
            .expect("participant id"),
        PresenceStatus::Busy
    );
    assert!(
        provider
            .presence_for_participant("joe@example.net")
            .is_err()
    );
}

#[tokio::test]
async fn subscribe_visible_posts_the_presence_subscription() {
    use std::sync::Mutex;

    struct Recording {
        seen: Mutex<Vec<Request>>,
    }

    impl CardTransport for &Recording {
        async fn send(&self, request: Request, _scope: Scope) -> ChatResult<ApiResponse> {
            self.seen.lock().expect("seen").push(request);
            Ok(ApiResponse {
                status: 200,
                body: json!({}),
                retry_after: None,
            })
        }
    }

    let transport = Recording {
        seen: Mutex::new(Vec::new()),
    };
    TeamsOrgLibraryPresence::subscribe_visible(
        &transport,
        "endpoint-1",
        "https://trouter.example/unifiedPresenceService",
        &["ada-guid".into()],
    )
    .await
    .expect("subscribe");

    let request = transport.seen.lock().expect("seen").remove(0);
    assert!(request.url.contains("/pubsub/subscriptions/endpoint-1"));
    let body = request.body.expect("body");
    assert_eq!(
        body["subscriptionsToAdd"][0]["mri"],
        "8:orgid:ada-guid"
    );
    assert_eq!(
        body["trouterUri"],
        "https://trouter.example/unifiedPresenceService"
    );
}

#[tokio::test]
async fn out_of_office_activity_is_away() {
    let transport = Canned {
        body: json!([{
            "mri": "8:orgid:ada-guid",
            "presence": {"availability": "Available", "activity": "OutOfOffice"}
        }]),
    };
    let mut provider = TeamsOrgLibraryPresence::connected(
        AccountId("teams-org".into()),
        PresenceStatus::Available,
    );
    let status = provider
        .fetch_participant_with_transport(&transport, "ada-guid")
        .await
        .expect("ooo");
    assert_eq!(status, PresenceStatus::Away);
}
