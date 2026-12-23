//! The sent time Teams stores on a message, on Org and Personal lines — fake transports only.

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Request};
use xbabel_teams::org_chat::latest_org_messages;
use xbabel_teams::personal_chat::latest_personal_messages;

struct OneAnswer(Value);

impl MessageTransport for &OneAnswer {
    async fn send(&self, _request: Request) -> ChatResult<ApiResponse> {
        Ok(ApiResponse {
            status: 200,
            body: self.0.clone(),
            retry_after: None,
        })
    }
}

fn answer(times: Value) -> OneAnswer {
    let mut message = json!({ "id": "1", "content": "hallo", "messagetype": "Text" });
    for (name, value) in times.as_object().expect("time fields") {
        message[name] = value.clone();
    }
    OneAnswer(json!({ "messages": [message], "_metadata": {} }))
}

#[tokio::test]
async fn an_org_line_carries_the_arrival_time_teams_stores() {
    let transport = answer(json!({ "originalarrivaltime": "2026-11-04T10:32:30.250Z" }));

    let lines = latest_org_messages(&transport, "19:ada_me@unq.gbl.spaces", "emea")
        .await
        .expect("Org history");

    assert_eq!(lines[0].sent_epoch_secs, Some(1_793_788_350));
}

#[tokio::test]
async fn an_org_line_without_an_arrival_time_carries_the_compose_time() {
    let transport = answer(json!({ "composetime": "2026-11-04T10:32:29.000Z" }));

    let lines = latest_org_messages(&transport, "19:ada_me@unq.gbl.spaces", "emea")
        .await
        .expect("Org history");

    assert_eq!(lines[0].sent_epoch_secs, Some(1_793_788_349));
}

#[tokio::test]
async fn a_personal_line_carries_the_arrival_time_teams_stores() {
    let transport = answer(json!({ "originalarrivaltime": "2026-11-04T10:32:30.000Z" }));

    let lines = latest_personal_messages(&transport, "19:joe_me@unq.gbl.spaces")
        .await
        .expect("Personal history");

    assert_eq!(lines[0].sent_epoch_secs, Some(1_793_788_350));
}
