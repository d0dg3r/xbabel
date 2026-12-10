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
pub(super) async fn mark_personal_read<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    last_arrival_ms: i64,
) -> Result<(), ProviderError> {
    PersonalProtocol::new()
        .ensure_researched(PersonalOperation::ReadReceipts)
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or(last_arrival_ms);
    let horizon = format!("{last_arrival_ms};{now_ms};0");
    Conversations::for_personal(transport)
        .set_read_horizon(conversation_id, &horizon)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
}
