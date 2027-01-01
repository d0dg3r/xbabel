//! New 1:1 chats of a personal account, as the New chat box of `teams.live.com` creates them.

use serde_json::json;
use session::{Method, Request};

use super::hosts::GROUPS_CREATE;
use super::protocol::{PersonalOperation, PersonalProtocol};
use crate::error::{Error, Result as ChatResult};
use crate::members::created_thread_id;
use crate::messages::{MessageTransport, ensure_success};

/// `createThread` of the consumer web client for one other person. Both members are full mris;
/// a person of an organization is `8:orgid:…`.
pub fn create_one_to_one_request(own_mri: &str, peer_mri: &str) -> Request {
    Request::with_body(
        Method::Post,
        GROUPS_CREATE.to_owned(),
        json!({
            "members": [
                { "id": own_mri, "role": "Admin" },
                { "id": peer_mri, "role": "Admin" },
            ],
            "properties": {
                "threadType": "chat",
                "chatFilesIndexId": 2,
                "fixedRoster": true,
                "uniquerosterthread": true,
            },
        }),
    )
}

/// Creates the 1:1 chat and answers with its id. Sends no message. The service does not mark
/// the chat as the only one of the two, so the caller looks for an existing one first.
pub async fn create_one_to_one<T: MessageTransport>(
    transport: &T,
    own_mri: &str,
    peer_mri: &str,
) -> ChatResult<String> {
    PersonalProtocol::new()
        .ensure_researched(PersonalOperation::CreateChat)
        .map_err(Error::from)?;
    let answer = transport
        .send(create_one_to_one_request(own_mri, peer_mri))
        .await?;
    ensure_success(&answer)?;
    created_thread_id(&answer.body).ok_or_else(|| {
        Error::UnexpectedAnswer(format!(
            "personal chat creation has no location (HTTP {})",
            answer.status
        ))
    })
}
