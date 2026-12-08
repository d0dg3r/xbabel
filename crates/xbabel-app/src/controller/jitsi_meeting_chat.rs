//! The meeting's own chat of a native Jitsi **Call**: one **MeetingChat** on the reserved
//! Jitsi account, for the length of the **Call**. It lives in memory only and is never
//! written to the store.

use super::*;

impl HubController {
    /// The Jitsi **Call** connected: its chat becomes the **Call**'s **MeetingChat**, empty.
    pub(crate) fn start_jitsi_meeting_chat(&mut self) {
        if self.live_jitsi_meeting_chat().is_some() {
            return;
        }
        let (title, context) = match self.jitsi_fallback.as_ref() {
            Some(stage) => (stage.title.clone(), stage.context),
            None => (String::new(), ContextKind::Work),
        };
        let summary = ConversationSummary {
            id: format!("jitsi:{}", self.jitsi_chat_seq),
            account_id: jitsi_hub_account_id(),
            context,
            kind: ConversationKind::MeetingChat,
            title,
            unread_count: 0,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        };
        self.jitsi_chat_seq += 1;
        self.live_conversation_lines.remove(&summary.id);
        self.call.active_call_conversation_id = Some(summary.id.clone());
        self.call.call_chat_unread_count = 0;
        self.jitsi_meeting_chat = Some(summary);
    }

    /// The **MeetingChat** of the live Jitsi **Call**. Gone once the **Call** has ended.
    pub(crate) fn live_jitsi_meeting_chat(&self) -> Option<&ConversationSummary> {
        self.jitsi_meeting_chat.as_ref().filter(|chat| {
            self.call.active_call_conversation_id.as_deref() == Some(chat.id.as_str())
        })
    }

    /// The Jitsi **Call** ended: its **MeetingChat** and every line of it are forgotten.
    pub(crate) fn end_jitsi_meeting_chat(&mut self) {
        let Some(chat) = self.jitsi_meeting_chat.take() else {
            return;
        };
        self.live_conversation_lines.remove(&chat.id);
        if self
            .open_thread
            .as_ref()
            .is_some_and(|thread| thread.conversation_id == chat.id)
        {
            self.open_thread = None;
        }
        if self.selected_conversation_id.as_deref() == Some(chat.id.as_str()) {
            self.selected_conversation_id = None;
        }
    }
}
