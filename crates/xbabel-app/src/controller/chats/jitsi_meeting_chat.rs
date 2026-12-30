//! The meeting's own chat of a native Jitsi **Call**: one **MeetingChat** on the reserved
//! Jitsi account, for the length of the **Call**. It lives in memory only and is never
//! written to the store.

use super::*;

/// The cockpit's way into the **MeetingChat** of the live **Call**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CockpitMeetingChat {
    pub conversation_id: String,
    pub title: String,
    /// The button that opens the **MeetingChat** under Groups.
    pub open_label: &'static str,
}

impl HubController {
    /// The cockpit entry for the **MeetingChat** of the live Jitsi **Call**, if one runs.
    pub fn active_call_meeting_chat(&self) -> Option<CockpitMeetingChat> {
        let chat = self.live_jitsi_meeting_chat()?;
        Some(CockpitMeetingChat {
            conversation_id: chat.id.clone(),
            title: chat.title.clone(),
            open_label: self.jitsi_meeting_chat_open_label(),
        })
    }

    /// The cockpit opens the **MeetingChat** of the live **Call** under Groups.
    pub fn open_active_call_meeting_chat(&mut self) -> Result<(), ProviderError> {
        let Some(entry) = self.active_call_meeting_chat() else {
            return Err(ProviderError::new(self.settings_conversation_missing()));
        };
        self.set_section(HubSection::Groups);
        self.open_account_conversation(&jitsi_hub_account_id(), &entry.conversation_id)
    }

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
        self.live_conversation_lines
            .remove(&(jitsi_hub_account_id(), summary.id.clone()));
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

    /// One message from the meeting's chat.
    pub(crate) fn on_jitsi_meeting_chat_line(&mut self, line: ChatLine) {
        let Some(chat) = self.jitsi_meeting_chat.as_mut() else {
            return;
        };
        chat.latest_line = line.body.clone();
        chat.latest_from_self = line.from_self;
        let id = chat.id.clone();
        self.note_transcript_consent_reply(&id, &line, None);
        if let Some(thread) = self
            .open_thread
            .as_mut()
            .filter(|t| t.conversation_id == id)
        {
            upsert_chat_line(&mut thread.lines, line.clone());
        }
        upsert_chat_line(self.live_lines_mut(&jitsi_hub_account_id(), &id), line);
    }

    /// Open the **MeetingChat** from memory; nothing is fetched and nothing is stored.
    pub(crate) fn open_jitsi_meeting_chat(&mut self, conversation_id: &str) {
        let lines = self
            .live_lines(&jitsi_hub_account_id(), conversation_id)
            .to_vec();
        self.selected_conversation_account = Some(jitsi_hub_account_id());
        self.note_opening();
        self.open_thread = Some(OpenThread {
            conversation_id: conversation_id.to_string(),
            lines,
        });
        self.remember_open_row();
    }

    /// Post `text` into the meeting's chat through the Jitsi `CallProvider`.
    pub(crate) fn send_jitsi_meeting_chat(&mut self, text: &str) -> Result<(), ProviderError> {
        self.call_provider_mut(&jitsi_hub_account_id())?
            .send_meeting_chat(text)
    }

    /// The Jitsi **Call** ended: its **MeetingChat** and every line of it are forgotten.
    pub(crate) fn end_jitsi_meeting_chat(&mut self) {
        let Some(chat) = self.jitsi_meeting_chat.take() else {
            return;
        };
        self.live_conversation_lines
            .remove(&(jitsi_hub_account_id(), chat.id.clone()));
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
