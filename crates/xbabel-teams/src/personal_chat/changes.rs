//! Edit, delete and react on a message of a Personal **Conversation**, written to
//! `teams.live.com` through the page.

use chatsvc::messages::{ConversationRef, MessageTransport, Messages};
use chatsvc::personal::chat::{set_reaction, unset_reaction};
use chatsvc::personal::messages_url;
use session::Request;
use xbabel_core::ProviderError;

use super::TeamsPersonalLibraryChat;
use crate::org_chat::edited_message_html;

/// One change of a message that already stands in the **Conversation**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PersonalMessageChange {
    Edit(String),
    Delete,
    UndoDelete,
    React(String),
    Unreact(String),
}

pub(super) async fn change_personal_message<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    message_id: &str,
    change: PersonalMessageChange,
) -> Result<(), ProviderError> {
    let conversation = ConversationRef::chat(conversation_id);
    let written = match change {
        PersonalMessageChange::Edit(text) => {
            let url = format!("{}/{message_id}", messages_url(conversation_id));
            let answer = transport
                .send(Request::get(url))
                .await
                .map_err(|err| ProviderError::new(err.to_string()))?;
            // Links live in the HTML of the message only. Unread, nothing is written.
            let html = edited_message_html(&answer.body, &text)?;
            Messages::for_personal(transport)
                .edit_message(&conversation, message_id, &html)
                .await
        }
        PersonalMessageChange::Delete => {
            Messages::for_personal(transport)
                .soft_delete_message(&conversation, message_id)
                .await
        }
        PersonalMessageChange::UndoDelete => {
            Messages::for_personal(transport)
                .undelete_message(&conversation, message_id)
                .await
        }
        PersonalMessageChange::React(reaction) => {
            let messages = Messages::for_personal(transport);
            set_reaction(&messages, conversation_id, message_id, &reaction).await
        }
        PersonalMessageChange::Unreact(reaction) => {
            let messages = Messages::for_personal(transport);
            unset_reaction(&messages, conversation_id, message_id, &reaction).await
        }
    };
    written.map_err(|err| ProviderError::new(err.to_string()))
}

impl TeamsPersonalLibraryChat {
    /// Writes `change` and waits for teams.live.com. The **Hub** takes the background way.
    pub(super) fn change_message(
        &self,
        conversation_id: &str,
        message_id: &str,
        change: PersonalMessageChange,
    ) -> Result<(), ProviderError> {
        let live = self
            .live_page_fetch
            .as_ref()
            .ok_or_else(|| ProviderError::new("Keine Verbindung zu teams.live.com"))?;
        live.transport
            .change_message(&live.runtime, conversation_id, message_id, change)
    }
}
