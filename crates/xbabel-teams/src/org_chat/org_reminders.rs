//! The reminders of a Teams Org **Account**: Teams keeps them, the **Hub** tick takes the list.

use super::*;
use chatsvc::ReminderChange as TeamsChange;
use xbabel_core::{MessageReminder, ReminderChange, catch_action_panic};

pub(super) type FinishedReminders = Result<Vec<MessageReminder>, ProviderError>;

/// Set, complete or remove the reminder on one message. `root_id` is the first post of a
/// **Channel** exchange, the message itself in a **Conversation**.
pub(super) async fn change_org_reminder<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    root_id: &str,
    message_id: &str,
    change: ReminderChange,
    region: &str,
) -> Result<(), ProviderError> {
    let change = match change {
        ReminderChange::Due { due_epoch_secs } => TeamsChange::Due(
            chrono::DateTime::from_timestamp(due_epoch_secs, 0)
                .ok_or_else(|| ProviderError::new("reminder time out of range"))?,
        ),
        ReminderChange::Done => TeamsChange::Complete,
        ReminderChange::Remove => TeamsChange::Delete,
    };
    Messages::with_transport(transport, region)
        .write_message_reminder(conversation_id, root_id, message_id, change)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
}

/// The reminders that are not completed.
async fn open_org_reminders<T: MessageTransport>(transport: T, region: &str) -> FinishedReminders {
    let listed = Messages::with_transport(transport, region)
        .list_message_reminders()
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(listed
        .into_iter()
        .filter(|reminder| reminder.completed_at.is_none())
        .map(|reminder| MessageReminder {
            conversation_id: reminder.conversation_id,
            root_id: reminder.root_id,
            message_id: reminder.message_id,
            author_name: reminder.author_name,
            preview: reminder.preview,
            due_epoch_secs: reminder.due_at.timestamp(),
        })
        .collect())
}

impl TeamsOrgLibraryChat {
    /// Start reading the reminders on a worker thread; `false` without chatsvc behind it.
    pub(super) fn begin_reminders_load(&self) -> bool {
        let Some(paging) = &self.paging else {
            return false;
        };
        let transport = paging.transport.clone();
        let region = paging.region.clone();
        let runtime = paging.runtime.clone();
        let landed = Arc::clone(&self.background_reminders);
        std::thread::spawn(move || {
            let loaded =
                catch_action_panic(|| runtime.block_on(open_org_reminders(transport, &region)));
            *landed.lock().expect("Org-Reminders") = Some(loaded);
        });
        true
    }

    /// The finished read of the reminders, once.
    pub(super) fn take_reminders_load(&self) -> Option<FinishedReminders> {
        self.background_reminders
            .lock()
            .expect("Org-Reminders")
            .take()
    }
}
