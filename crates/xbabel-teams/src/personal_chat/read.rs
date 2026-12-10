//! Personal mark-read: the read horizon on the consumer chat service of `teams.live.com`.
//!
//! Same property and shape as Org (`consumptionhorizon` = `<last arrival ms>;<now ms>;0`), sent
//! through the Personal page fetch so SkypeToken and cookies stay in the page.

use std::time::{SystemTime, UNIX_EPOCH};

use chatsvc::Conversations;
use chatsvc::messages::MessageTransport;
use chatsvc::personal::{PersonalOperation, PersonalProtocol};
use xbabel_core::ProviderError;

/// Write the read horizon of `conversation_id` up to the message that arrived at `last_arrival_ms`.
/// `unhide_in_teams` also sends the Org «show again» request: Teams keeps the **Conversation**
/// hidden, and once read, it would leave the list (conversation-list-web-parity ticket 08).
pub(super) async fn mark_personal_read<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    last_arrival_ms: i64,
    unhide_in_teams: bool,
) -> Result<(), ProviderError> {
    PersonalProtocol::new()
        .ensure_researched(PersonalOperation::ReadReceipts)
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or(last_arrival_ms);
    let horizon = format!("{last_arrival_ms};{now_ms};0");
    let conversations = Conversations::for_personal(transport);
    conversations
        .set_read_horizon(conversation_id, &horizon)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    if !unhide_in_teams {
        return Ok(());
    }
    conversations
        .set_hidden_at(conversation_id, None)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
}
