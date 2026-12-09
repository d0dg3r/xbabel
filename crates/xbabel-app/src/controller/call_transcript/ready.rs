//! «Transkript bereit»: the desktop notice after a speech run stored its **Transcript**. It
//! follows the **Hub** notification switch and the **QuietHours** of the **Account**'s context.

use super::*;

/// One desktop notice «Transkript bereit».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranscriptReadyNotice {
    pub summary: String,
    /// The **Conversation** the **Transcript** sits at.
    pub body: String,
}

impl HubController {
    /// The notice for the **Transcript**s stored since the last call, at `local_hour` of the
    /// shell's clock. `None` when there is none, the notification switch is off, or
    /// **QuietHours** silence it. Either way the stored ones are taken.
    pub fn take_transcript_ready_notice(
        &mut self,
        local_hour: u8,
    ) -> Option<TranscriptReadyNotice> {
        let ready = std::mem::take(&mut self.call_transcripts.ready);
        let (account_id, conversation_id) = ready.into_iter().last()?;
        let context = self
            .config
            .accounts
            .iter()
            .find(|account| account.id == account_id)
            .map_or(ContextKind::Work, |account| account.context);
        if !self.hub_notification_sound() || !self.quiet_allows(context, local_hour) {
            return None;
        }
        let body = self
            .conversation_for(&conversation_id)
            .map(|conversation| conversation.title.clone())
            .unwrap_or_default();
        Some(TranscriptReadyNotice {
            summary: self.transcript_ready_summary().into(),
            body,
        })
    }
}
