//! A message typed on several lines reaches Teams on several lines (spec
//! `hub-upstream-ui-ports`, ticket 17). Teams gets HTML, where a bare line feed is a space.
//! Fake transports only.

use std::sync::Mutex;

use chatsvc::Result as ChatResult;
use chatsvc::messages::MessageTransport;
use serde_json::json;
use session::{ApiResponse, Request};
use xbabel_teams::org_chat::{
    send_org_channel_text, send_org_mention, send_org_reply, send_org_text,
};
use xbabel_teams::personal_chat::send_personal_text;

const CHAT: &str = "19:ada_me@unq.gbl.spaces";

/// Accepts every request and keeps it.
#[derive(Default)]
struct Accepting(Mutex<Vec<Request>>);

impl Accepting {
    /// The HTML of the one message that was posted.
    fn content(&self) -> String {
        let requests = self.0.lock().expect("requests");
        requests[0].body.as_ref().expect("a body")["content"]
            .as_str()
            .expect("content")
            .to_string()
    }
}

impl MessageTransport for &Accepting {
    async fn send(&self, request: Request) -> ChatResult<ApiResponse> {
        self.0.lock().expect("requests").push(request);
        Ok(ApiResponse {
            status: 201,
            body: json!({"OriginalArrivalTime": 1}),
            retry_after: None,
        })
    }
}

#[tokio::test]
async fn an_org_message_keeps_its_lines_and_its_empty_line() {
    let transport = Accepting::default();

    send_org_text(
        &transport,
        CHAT,
        "Hi Ada\n\n1 < 2\n<br> & so on",
        "Joe",
        "emea",
    )
    .await
    .expect("send");

    assert_eq!(
        transport.content(),
        "Hi Ada<br><br>1 &lt; 2<br>&lt;br&gt; &amp; so on"
    );
}

#[tokio::test]
async fn a_channel_message_keeps_its_lines() {
    let transport = Accepting::default();

    send_org_channel_text(
        &transport,
        "emea",
        "19:channel-general@thread.tacv2",
        "Release\nto <prod>",
        "Joe",
    )
    .await
    .expect("send");

    assert_eq!(transport.content(), "Release<br>to &lt;prod&gt;");
}

#[tokio::test]
async fn an_org_reply_keeps_its_lines_and_its_quote() {
    let transport = Accepting::default();

    send_org_reply(
        &transport,
        CHAT,
        "Yes\nat 9",
        "1791368000010",
        "When?",
        "Joe",
        "emea",
    )
    .await
    .expect("send");

    assert_eq!(
        transport.content(),
        "Yes<br>at 9<attachment id=\"1791368000010\"></attachment>"
    );
}

#[tokio::test]
async fn an_org_message_with_a_mention_keeps_its_lines() {
    let transport = Accepting::default();

    send_org_mention(
        &transport,
        CHAT,
        "Ada\nplease look",
        "8:orgid:ada",
        "Ada",
        "Joe",
        "emea",
    )
    .await
    .expect("send");

    assert_eq!(transport.content(), "Ada<br>please look");
}

#[tokio::test]
async fn a_personal_message_keeps_its_lines() {
    let transport = Accepting::default();

    send_personal_text(
        &transport,
        "19:joe_me@unq.gbl.spaces",
        "Milk\nBread & <butter>",
        "Joe",
    )
    .await
    .expect("send");

    assert_eq!(
        transport.content(),
        "<p>Milk<br>Bread &amp; &lt;butter&gt;</p>"
    );
}

#[tokio::test]
async fn a_code_block_in_a_reply_keeps_its_line_feeds() {
    let transport = Accepting::default();

    send_org_reply(
        &transport,
        CHAT,
        "Try\nthis\n```\nlet a = 1;\nlet b = 2;\n```",
        "1791368000010",
        "How?",
        "Joe",
        "emea",
    )
    .await
    .expect("send");

    assert_eq!(
        transport.content(),
        "<p>Try<br>this</p><pre><code>let a = 1;\nlet b = 2;</code></pre>\
         <attachment id=\"1791368000010\"></attachment>"
    );
}

#[tokio::test]
async fn a_message_on_one_line_is_written_as_typed() {
    let (org, personal) = (Accepting::default(), Accepting::default());

    send_org_text(&org, CHAT, "ping", "Joe", "emea")
        .await
        .expect("send");
    send_personal_text(&personal, "19:joe_me@unq.gbl.spaces", "ping", "Joe")
        .await
        .expect("send");

    assert_eq!(org.content(), "ping");
    assert_eq!(personal.content(), "<p>ping</p>");
}
