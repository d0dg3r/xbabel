//! The person card of who wrote a message of the open **Conversation** or **Channel**.

use super::*;

impl HubController {
    /// Open the card of the **Person** who wrote `message_id`. The author is matched by the id
    /// the **Provider** gives, never by name: two people can share one. Without a **Person** to
    /// show, nothing opens.
    pub fn open_person_sheet_from_message(&mut self, message_id: &str, now_epoch_secs: i64) {
        let Some((name, email)) = self.message_author(message_id) else {
            return;
        };
        self.open_person_sheet_for_participant(&name, Some(&email), now_epoch_secs);
    }

    /// Name and email of the author, from their Direct **Conversation** on the **Account** of
    /// the open row.
    fn message_author(&self, message_id: &str) -> Option<(String, String)> {
        let (account_id, _) = self.open_row()?;
        let open = self.open_thread.as_ref()?;
        let line = open.lines.iter().find(|line| line.id == message_id)?;
        if line.from_self {
            return None;
        }
        let author = Self::presence_participant_key(line.sender_id.as_deref()?);
        let chat = self.cached_conversations.iter().find(|chat| {
            chat.account_id == account_id
                && chat
                    .direct_participant_id
                    .as_deref()
                    .is_some_and(|id| Self::presence_participant_key(id) == author)
        })?;
        let email = chat.direct_participant_email.clone()?;
        Some((self.conversation_row_title(chat), email))
    }
}
