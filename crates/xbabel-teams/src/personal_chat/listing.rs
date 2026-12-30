//! The Personal CSA listing: every **Conversation** the Teams web window lists, with when each
//! last received a message (ADR-0033).

use std::collections::HashMap;

use chatsvc::messages::MessageTransport;
use chatsvc::personal::{PersonalOperation, PersonalProtocol, fetch_updates};
use serde_json::Value;
use xbabel_core::{AccountId, ConversationSummary, ProviderError};

use super::personal_message::{own_mri_from_csa_chats, summaries_from_csa_chats};
use super::profiles;
use crate::org_chat::last_message_epochs;

/// Personal CSA Conversations plus when each one last received a message.
pub struct PersonalConversationListing {
    pub conversations: Vec<ConversationSummary>,
    pub last_message_epochs: HashMap<String, i64>,
    /// The signed-in **Account**'s own MRI when a row names it.
    pub own_mri: Option<String>,
}

/// Fetch Personal CSA updates and map stored Conversation kinds to Hub summaries.
pub async fn list_personal_conversations<T: MessageTransport>(
    transport: T,
    account_id: &AccountId,
    signed_in_mri: &str,
) -> Result<Vec<ConversationSummary>, ProviderError> {
    list_personal_conversation_listing(transport, account_id, signed_in_mri)
        .await
        .map(|listing| listing.conversations)
}

pub(super) async fn list_personal_conversation_listing<T: MessageTransport>(
    transport: T,
    account_id: &AccountId,
    signed_in_mri: &str,
) -> Result<PersonalConversationListing, ProviderError> {
    PersonalProtocol::new()
        .ensure_researched(PersonalOperation::ListConversations)
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let updates = fetch_updates(&transport, None)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let rows = updates
        .get("chats")
        .and_then(Value::as_array)
        .map(|rows| rows.as_slice())
        .unwrap_or(&[]);
    let mut conversations = summaries_from_csa_chats(rows, account_id, signed_in_mri);
    profiles::enrich_missing_titles(&transport, &mut conversations).await;
    Ok(PersonalConversationListing {
        conversations,
        last_message_epochs: last_message_epochs(rows).collect(),
        own_mri: own_mri_from_csa_chats(rows),
    })
}

/// The signed-in **Account**'s own MRI, or `None` while no **Conversation** names it.
pub(crate) async fn own_personal_mri<T: MessageTransport>(
    transport: &T,
) -> Result<Option<String>, ProviderError> {
    let updates = fetch_updates(transport, None)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let rows = updates.get("chats").and_then(Value::as_array);
    Ok(rows.and_then(|rows| own_mri_from_csa_chats(rows)))
}
