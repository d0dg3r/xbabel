//! **TranscriptConsent** for *Whole call* (spec «Asking for consent»): the request the user
//! sends with one click (ADR-0013), the replies in the **Conversation** of the **Call**, the
//! «mündlich» mark, and the gate that starts the remote side only after every yes.

use super::*;

/// *Whole call* on the running capture.
pub(super) struct WholeCall {
    /// The user clicked «Anfrage senden»; only replies after it count.
    request_sent: bool,
}

impl HubController {
    /// *Whole call*: the microphone runs at once (the *Own voice* fallback), and the request is
    /// prepared but never sent without the user's click.
    pub fn start_whole_call_transcript(&mut self) {
        self.begin_call_transcript(Some(WholeCall {
            request_sent: false,
        }));
    }

    /// The request text for the **Call**'s **Account**, as it will be sent.
    fn transcript_consent_request_text(&self) -> Option<String> {
        let capture = self.call_transcripts.capture.as_ref()?;
        capture.whole_call.as_ref()?;
        let name = self.account_display_name(&capture.account_id);
        Some(self.transcript_consent_request(&name))
    }

    /// The user's click: sends the request into the **Conversation** of the **Call**. Replies
    /// count from now on. The **Hub** never calls this by itself (ADR-0013).
    pub fn send_transcript_consent_request(&mut self) -> Result<(), ProviderError> {
        let Some(text) = self.transcript_consent_request_text() else {
            return Ok(());
        };
        let conversation_id = self
            .call_transcripts
            .capture
            .as_ref()
            .map(|capture| capture.conversation_id.clone())
            .unwrap_or_default();
        self.send_conversation_text(&conversation_id, &text)?;
        if let Some(whole_call) = self
            .call_transcripts
            .capture
            .as_mut()
            .and_then(|capture| capture.whole_call.as_mut())
        {
            whole_call.request_sent = true;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
