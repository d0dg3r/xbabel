//! Pin, mute, and hide flags for one Org **Conversation** row.

use super::{ConversationListFlags, TeamsOrgLibraryChat};

impl TeamsOrgLibraryChat {
    /// Pin, mute, and hide flags for a Hub list test when no live page is attached.
    pub fn with_list_flags(mut self, flags: Vec<(String, bool, bool, bool)>) -> Self {
        self.list_flags_override = flags
            .into_iter()
            .map(|(id, pinned, muted, hidden)| {
                (
                    id,
                    ConversationListFlags {
                        pinned,
                        muted,
                        hidden,
                    },
                )
            })
            .collect();
        self
    }

    pub(super) fn list_flag(&self, conversation_id: &str) -> ConversationListFlags {
        if let Some(flags) = self.list_flags_override.get(conversation_id) {
            return *flags;
        }
        self.paging
            .as_ref()
            .and_then(|paging| {
                paging
                    .state
                    .lock()
                    .expect("Org-Paging")
                    .list_flags
                    .get(conversation_id)
                    .copied()
            })
            .unwrap_or_default()
    }
}
