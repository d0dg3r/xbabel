//! A send that may be tried twice reaches Teams once: the post carries the id of its
//! `SendAttempt`, and a retry looks for that id before it posts (hub-upstream-ui-ports 26).

use chatsvc::Error;
use chatsvc::messages::MessageTransport;
use serde_json::{Value, json};
use session::{ApiResponse, Method, Request};
use xbabel_core::SendAttempt;

/// The newest messages a retry looks through.
const LOOK_BACK: &str = "view=msnp24Equivalent|supportsMessageProperties&pageSize=200&startTime=1";

/// Hands every request on; only the post of a message is changed or left out.
pub(crate) struct SendOnce<T> {
    transport: T,
    attempt: SendAttempt,
}

impl<T: MessageTransport> SendOnce<T> {
    pub(crate) fn new(transport: T, attempt: SendAttempt) -> Self {
        Self { transport, attempt }
    }

    /// The server id of the message an earlier try posted.
    async fn posted_before(&self, messages_url: &str) -> chatsvc::Result<Option<Value>> {
        let page = self
            .transport
            .send(Request::get(format!("{messages_url}?{LOOK_BACK}")))
            .await?;
        if page.status == 404 {
            // Nothing can be in a conversation that is gone.
            return Ok(None);
        }
        let Some(messages) = page.body["messages"]
            .as_array()
            .filter(|_| page.is_success())
        else {
            // Whether it arrived is not known, so it is not sent again.
            let message = format!("no message list, HTTP {}", page.status);
            return Err(Error::UnexpectedAnswer(message));
        };
        let wanted = self.attempt.message_id();
        let posted = messages
            .iter()
            .find(|message| match &message["clientmessageid"] {
                Value::String(id) => id == wanted,
                Value::Number(id) => id.to_string() == wanted,
                _ => false,
            });
        Ok(posted.map(|message| message["id"].clone()))
    }
}

impl<T: MessageTransport> MessageTransport for SendOnce<T> {
    async fn send(&self, mut request: Request) -> chatsvc::Result<ApiResponse> {
        let posts_message = request.method == Method::Post && request.url.ends_with("/messages");
        let id = request
            .body
            .as_mut()
            .filter(|_| posts_message)
            .and_then(|body| body.get_mut("clientmessageid"));
        let Some(id) = id else {
            return self.transport.send(request).await;
        };
        *id = json!(self.attempt.message_id());
        if self.attempt.is_retry()
            && let Some(id) = self.posted_before(&request.url).await?
        {
            return Ok(ApiResponse {
                status: 201,
                body: json!({ "OriginalArrivalTime": id }),
                retry_after: None,
            });
        }
        self.transport.send(request).await
    }
}
