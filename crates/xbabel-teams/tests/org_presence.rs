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
    assert_eq!(body["subscriptionsToAdd"][0]["mri"], "8:orgid:ada-guid");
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
    assert_eq!(status, Some(PresenceStatus::Away));
}

/// One Org lookup of Ada, answered with `presence`.
async fn looked_up(presence: Value) -> Option<PresenceStatus> {
    let transport = Canned {
        body: json!([{"mri": "8:orgid:ada-guid", "presence": presence}]),
    };
    TeamsOrgLibraryPresence::connected(AccountId("teams-org".into()), PresenceStatus::Available)
        .lookup_open_direct(&transport, "ada-guid")
        .await
        .expect("Teams answered")
}

#[tokio::test]
async fn an_org_offline_without_a_device_is_unknown_and_with_one_stays_offline() {
    let offline = |device: Value| json!({"availability": "Offline", "activity": "Offline", "deviceType": device});

    assert_eq!(looked_up(offline(Value::Null)).await, None);
    assert_eq!(looked_up(offline(json!(""))).await, None);
    assert_eq!(
        looked_up(offline(json!("Mobile"))).await,
        Some(PresenceStatus::Offline)
    );
}

#[tokio::test]
async fn an_org_lookup_reads_every_other_presence_without_asking_for_a_device() {
    for (availability, activity, expected) in [
        ("Available", "Available", PresenceStatus::Available),
        ("DoNotDisturb", "Presenting", PresenceStatus::Busy),
        ("BeRightBack", "BeRightBack", PresenceStatus::Away),
        ("Busy", "InACall", PresenceStatus::InCall),
        ("Offline", "OutOfOffice", PresenceStatus::Away),
    ] {
        assert_eq!(
            looked_up(json!({"availability": availability, "activity": activity})).await,
            Some(expected),
            "{availability}/{activity}"
        );
    }
    assert_eq!(
        looked_up(json!({"availability": "PresenceUnknown"})).await,
        None
    );
}

/// The lookup names «out of office» in the calendar, not in the activity.
#[tokio::test]
async fn an_out_of_office_calendar_is_away_even_offline_without_a_device() {
    assert_eq!(
        looked_up(json!({
            "availability": "Offline",
            "activity": "Offline",
            "calendarData": {"isOutOfOffice": true}
        }))
        .await,
        Some(PresenceStatus::Away)
    );
}

/// Automatic replies do not hide what the person does right now.
#[tokio::test]
async fn an_out_of_office_calendar_leaves_every_presence_but_offline_alone() {
    for (availability, activity, expected) in [
        ("Busy", "InACall", PresenceStatus::InCall),
        ("Busy", "Busy", PresenceStatus::Busy),
        ("Available", "Available", PresenceStatus::Available),
    ] {
        assert_eq!(
            looked_up(json!({
                "availability": availability,
                "activity": activity,
                "calendarData": {"isOutOfOffice": true}
            }))
            .await,
            Some(expected),
            "{availability}/{activity}"
        );
    }
}

/// An answer that says nothing about the person is a failed lookup, not «unknown».
#[tokio::test]
async fn an_org_answer_without_an_availability_is_an_error() {
    let transport = Canned {
        body: json!([{"mri": "8:orgid:ada-guid", "presence": {}}]),
    };
    TeamsOrgLibraryPresence::connected(AccountId("teams-org".into()), PresenceStatus::Available)
        .lookup_open_direct(&transport, "ada-guid")
        .await
        .expect_err("no availability, no reading");
}
