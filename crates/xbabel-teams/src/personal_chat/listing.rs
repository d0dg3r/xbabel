//! The Personal CSA listing: every **Conversation** the Teams web window lists, with when each
//! last received a message (ADR-0033).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use chatsvc::ActivityFeed;
use chatsvc::messages::MessageTransport;
use chatsvc::personal::{PersonalOperation, PersonalProtocol, activity_feed_url, fetch_updates};
use serde_json::Value;
use xbabel_core::{AccountId, ConversationSummary, ProviderError};

use super::personal_message::{own_mri_from_csa_chats, summaries_from_csa_chats};
use super::presence::PersonalPresenceBook;
use super::profiles;
use crate::activity_mentions::mentioned_rows;
use crate::org_chat::last_message_epochs;

/// Personal CSA Conversations plus when each one last received a message.
pub struct PersonalConversationListing {
    pub conversations: Vec<ConversationSummary>,
    pub last_message_epochs: HashMap<String, i64>,
    /// The signed-in **Account**'s own MRI when a row names it.
    pub own_mri: Option<String>,
    /// Rows the activity feed names; empty until [`list_with_mentions`] read it.
    pub mentioned: Vec<String>,
}

/// What the provider keeps of its last listing besides the rows.
#[derive(Clone, Debug, Default)]
pub(super) struct PersonalListed {
    epochs: Arc<Mutex<HashMap<String, i64>>>,
    mentioned: Arc<Mutex<Vec<String>>>,
}

impl PersonalListed {
    /// Keeps the rest of `listing` and gives its rows back.
    pub(super) fn keep(
        &self,
        listing: PersonalConversationListing,
        presence_book: &PersonalPresenceBook,
    ) -> Vec<ConversationSummary> {
        *self.epochs.lock().expect("Personal-Aktivität") = listing.last_message_epochs;
        *self.mentioned.lock().expect("Personal-Erwähnungen") = listing.mentioned;
        presence_book.learn_own_mri(listing.own_mri.as_deref());
        listing.conversations
    }

    pub(super) fn epoch_secs(&self, conversation_id: &str) -> Option<i64> {
        let epochs = self.epochs.lock().expect("Personal-Aktivität");
        epochs.get(conversation_id).copied()
    }

    pub(super) fn mentioned(&self) -> Vec<String> {
        self.mentioned.lock().expect("Personal-Erwähnungen").clone()
    }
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

async fn list_personal_conversation_listing<T: MessageTransport>(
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
    let own_mri = own_mri_from_csa_chats(rows);
    // A row cannot always tell which member is the **Account**; another row can.
    let signed_in_mri = own_mri.as_deref().unwrap_or(signed_in_mri);
    let mut conversations = summaries_from_csa_chats(rows, account_id, signed_in_mri);
    profiles::enrich_missing_titles(&transport, &mut conversations).await;
    Ok(PersonalConversationListing {
        conversations,
        last_message_epochs: last_message_epochs(rows).collect(),
        own_mri,
        mentioned: Vec::new(),
    })
}

/// The listing, then the activity feed on the consumer host over `feed`.
pub(super) async fn list_with_mentions<T: MessageTransport>(
    transport: T,
    feed: T,
    account_id: &AccountId,
    signed_in_mri: &str,
) -> Result<PersonalConversationListing, ProviderError> {
    let mut listing =
        list_personal_conversation_listing(transport, account_id, signed_in_mri).await?;
    let feed = ActivityFeed::with_conversation_url(feed, activity_feed_url());
    listing.mentioned = mentioned_rows(feed).await;
    Ok(listing)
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
