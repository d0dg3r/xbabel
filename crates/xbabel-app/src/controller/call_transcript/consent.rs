//! **TranscriptConsent** for *Whole call* (spec «Asking for consent»): the request the user
//! sends with one click (ADR-0013), the replies in the **Conversation** of the **Call**, the
//! «mündlich» mark, and the gate that starts the remote side only after every yes.

use super::*;
use xbabel_core::{MessagePart, TranscriptConsent, TranscriptConsentAnswer, TranscriptConsentWay};

/// *Whole call* on the running capture.
pub(super) struct WholeCall {
    /// The user clicked «Anfrage senden»; only replies after it count.
    request_sent: bool,
    /// One per remote **Participant** of the **Call**.
    pub(super) consents: Vec<TranscriptConsent>,
    /// Joined after the request was sent and not yet agreed: the remote side pauses for them.
    newcomers: Vec<String>,
    /// Newcomers the request has not reached yet: their replies count only after
    /// «Erneut anfragen».
    unasked: Vec<String>,
    /// The dominant speaker from each change on, in ms on the capture clock; `None` when the
    /// **Provider** names nobody of the **Call**.
    pub(super) speakers: Vec<(u64, Option<String>)>,
}

impl WholeCall {
    /// Every remote **Participant** agreed: the remote side may be captured.
    fn allows_remote(&self) -> bool {
        !self.consents.is_empty()
            && self
                .consents
                .iter()
                .all(|consent| consent.answer == TranscriptConsentAnswer::Agreed)
    }
}

/// One remote **Participant** in the cockpit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranscriptConsentChip {
    pub participant_id: String,
    /// `Ada · wartet`.
    pub label: String,
    /// Still waiting: the «mündlich» mark is offered.
    pub waiting: bool,
}

/// The consent strip of the cockpit while *Whole call* is chosen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranscriptConsentView {
    /// The request as it will be sent; `None` once it is sent.
    pub preview: Option<String>,
    pub send_label: String,
    pub spoken_label: String,
    pub chips: Vec<TranscriptConsentChip>,
    /// The remote side waits for these newcomers to agree.
    pub paused: Option<String>,
    /// «Erneut anfragen», while a newcomer has not been asked yet.
    pub ask_again_label: Option<String>,
}

/// A whole reply from the fixed word lists; anything else is no answer.
fn answer_in_reply(body: &str) -> Option<TranscriptConsentAnswer> {
    match body.trim().to_lowercase().as_str() {
        "ja" | "yes" | "ok" | "okay" | "einverstanden" | "👍" => {
            Some(TranscriptConsentAnswer::Agreed)
        }
        "nein" | "no" | "stopp" | "stop" | "👎" => Some(TranscriptConsentAnswer::Refused),
        _ => None,
    }
}

impl HubController {
    /// *Whole call*: the microphone runs at once (the *Own voice* fallback), and the request is
    /// prepared but never sent without the user's click. Not offered when the **Provider**
    /// reports no remote **Participant**s.
    pub fn start_whole_call_transcript(&mut self) {
        let consents: Vec<TranscriptConsent> = self
            .call_media_surface()
            .map(|surface| surface.tiles)
            .unwrap_or_default()
            .into_iter()
            .map(|tile| TranscriptConsent {
                participant_id: tile.participant.id,
                display_name: tile.participant.display_name,
                answer: TranscriptConsentAnswer::Waiting,
                way: None,
                answered_epoch_secs: None,
            })
            .collect();
        if consents.is_empty() {
            return;
        }
        self.begin_call_transcript(Some(WholeCall {
            request_sent: false,
            consents,
            newcomers: Vec::new(),
            unasked: Vec::new(),
            speakers: Vec::new(),
        }));
    }

    /// The **Provider** lists remote **Participant**s for the **Call**; without them *Whole call*
    /// is not offered.
    pub(super) fn transcript_has_remote_participants(&self) -> bool {
        self.call_media_surface()
            .is_some_and(|surface| !surface.tiles.is_empty())
    }

    /// The consent strip of the cockpit, while *Whole call* runs.
    pub fn transcript_consent_view(&self) -> Option<TranscriptConsentView> {
        let whole_call = self
            .call_transcripts
            .capture
            .as_ref()?
            .whole_call
            .as_ref()?;
        let preview = if whole_call.request_sent {
            None
        } else {
            self.transcript_consent_request_text()
        };
        let chips = whole_call
            .consents
            .iter()
            .map(|consent| TranscriptConsentChip {
                participant_id: consent.participant_id.clone(),
                label: self.transcript_consent_chip_label(consent),
                waiting: consent.answer == TranscriptConsentAnswer::Waiting,
            })
            .collect();
        let waiting_newcomers: Vec<&str> = whole_call
            .consents
            .iter()
            .filter(|consent| {
                consent.answer != TranscriptConsentAnswer::Agreed
                    && whole_call.newcomers.contains(&consent.participant_id)
            })
            .map(|consent| consent.display_name.as_str())
            .collect();
        let paused = (!waiting_newcomers.is_empty())
            .then(|| self.transcript_consent_paused(&waiting_newcomers.join(", ")));
        Some(TranscriptConsentView {
            preview,
            send_label: self.transcript_consent_send_label().into(),
            spoken_label: self.transcript_consent_spoken_label().into(),
            chips,
            paused,
            ask_again_label: (!whole_call.unasked.is_empty())
                .then(|| self.transcript_consent_ask_again_label().into()),
        })
    }

    /// The request text for the **Call**'s **Account**, as it will be sent.
    fn transcript_consent_request_text(&self) -> Option<String> {
        let capture = self.call_transcripts.capture.as_ref()?;
        capture.whole_call.as_ref()?;
        let name = self.account_display_name(&capture.account_id);
        Some(self.transcript_consent_request(&name, self.transcript_request_language()))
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
        if let Some(whole_call) = self.whole_call_mut() {
            whole_call.request_sent = true;
            whole_call.unasked.clear();
        }
        Ok(())
    }

    /// The user's click on «Erneut anfragen» after a newcomer joined: the same request again,
    /// into the same chat. Never sent by the **Hub** itself (ADR-0013).
    pub fn ask_transcript_consent_again(&mut self) -> Result<(), ProviderError> {
        self.send_transcript_consent_request()
    }

    fn whole_call_mut(&mut self) -> Option<&mut WholeCall> {
        self.call_transcripts
            .capture
            .as_mut()
            .and_then(|capture| capture.whole_call.as_mut())
    }

    /// A new line in a **Conversation** or **MeetingChat**: a reply to the request when it is in
    /// the chat of the **Call**, came after the request, and is a whole word from the lists.
    /// `received_epoch_secs` is `None` when the **Provider** gives no time (Jitsi).
    pub(crate) fn note_transcript_consent_reply(
        &mut self,
        conversation_id: &str,
        line: &ChatLine,
        received_epoch_secs: Option<i64>,
    ) {
        if line.from_self
            || self
                .call_transcripts
                .capture
                .as_ref()
                .is_none_or(|capture| capture.conversation_id != conversation_id)
        {
            return;
        }
        let Some(answer) = answer_in_reply(&line.body) else {
            return;
        };
        let Some(whole_call) = self.whole_call_mut().filter(|whole| whole.request_sent) else {
            return;
        };
        let sender = line.sender_id.as_deref();
        if sender.is_some_and(|id| whole_call.unasked.iter().any(|unasked| unasked == id)) {
            return;
        }
        // A lone **Participant** also answers through a reply that names no sender; a reply from
        // another member of the chat never counts.
        let single = whole_call.consents.len() == 1 && sender.is_none();
        let Some(consent) = whole_call
            .consents
            .iter_mut()
            .find(|consent| single || Some(consent.participant_id.as_str()) == sender)
        else {
            return;
        };
        consent.answer = answer;
        consent.way = Some(TranscriptConsentWay::Reply);
        consent.answered_epoch_secs = received_epoch_secs;
        self.sync_remote_transcript_capture();
    }

    /// The request itself changed in the chat of the **Call**: a 👍 reaction on it (Teams key
    /// `like`) counts as consent of the **Participant** who reacted. Only a **Provider** that
    /// reports reactions on messages gets here (Teams Org, from the refetched message).
    pub(crate) fn note_transcript_consent_reactions(
        &mut self,
        conversation_id: &str,
        line: &ChatLine,
        received_epoch_secs: i64,
    ) {
        let same_text = |a: &str, b: &str| a.split_whitespace().eq(b.split_whitespace());
        let is_request = line.from_self
            && self
                .call_transcripts
                .capture
                .as_ref()
                .is_some_and(|capture| capture.conversation_id == conversation_id)
            && self
                .transcript_consent_request_text()
                .is_some_and(|request| same_text(&request, &line.body));
        if !is_request {
            return;
        }
        let Some(whole_call) = self.whole_call_mut().filter(|whole| whole.request_sent) else {
            return;
        };
        let thumbs_up = line.parts.iter().filter_map(|part| match part {
            MessagePart::Reaction {
                key,
                user_id: Some(user_id),
            } if key == "like" => Some(user_id.as_str()),
            _ => None,
        });
        let mut changed = false;
        for user_id in thumbs_up {
            let Some(consent) = whole_call.consents.iter_mut().find(|consent| {
                consent.answer != TranscriptConsentAnswer::Agreed
                    && !whole_call.unasked.contains(&consent.participant_id)
                    && consent
                        .participant_id
                        .strip_prefix("8:orgid:")
                        .unwrap_or(&consent.participant_id)
                        == user_id
            }) else {
                continue;
            };
            consent.answer = TranscriptConsentAnswer::Agreed;
            consent.way = Some(TranscriptConsentWay::Reaction);
            consent.answered_epoch_secs = Some(received_epoch_secs);
            changed = true;
        }
        if changed {
            self.sync_remote_transcript_capture();
        }
    }

    /// The user asked aloud and heard a yes: «mündlich» counts as consent. `now_epoch_secs` is
    /// the moment of the click.
    pub fn mark_transcript_consent_spoken(&mut self, participant_id: &str, now_epoch_secs: i64) {
        let Some(consent) = self.whole_call_mut().and_then(|whole| {
            whole
                .consents
                .iter_mut()
                .find(|consent| consent.participant_id == participant_id)
        }) else {
            return;
        };
        consent.answer = TranscriptConsentAnswer::Agreed;
        consent.way = Some(TranscriptConsentWay::Spoken);
        consent.answered_epoch_secs = Some(now_epoch_secs);
        self.sync_remote_transcript_capture();
    }

    /// The **Hub** tick: a **Participant** who joined since gets a waiting **TranscriptConsent**,
    /// so the remote side pauses until they agree. One who left while still waiting no longer
    /// holds the pause; an answer already given stays in the record. The request is never
    /// re-sent by itself.
    pub(super) fn note_transcript_newcomers(&mut self) {
        let tiles = self
            .call_media_surface()
            .map(|surface| surface.tiles)
            .unwrap_or_default();
        let Some(whole_call) = self.whole_call_mut() else {
            return;
        };
        let mut changed = false;
        if !tiles.is_empty() {
            let present = |id: &String| tiles.iter().any(|tile| tile.participant.id == *id);
            let before = whole_call.consents.len();
            whole_call.consents.retain(|consent| {
                consent.answer != TranscriptConsentAnswer::Waiting
                    || present(&consent.participant_id)
            });
            whole_call.newcomers.retain(present);
            whole_call.unasked.retain(present);
            changed = whole_call.consents.len() != before;
        }
        for tile in tiles {
            let id = tile.participant.id;
            if whole_call
                .consents
                .iter()
                .any(|consent| consent.participant_id == id)
            {
                continue;
            }
            if whole_call.request_sent {
                whole_call.newcomers.push(id.clone());
                whole_call.unasked.push(id.clone());
            }
            whole_call.consents.push(TranscriptConsent {
                participant_id: id,
                display_name: tile.participant.display_name,
                answer: TranscriptConsentAnswer::Waiting,
                way: None,
                answered_epoch_secs: None,
            });
            changed = true;
        }
        if changed {
            self.sync_remote_transcript_capture();
        }
    }

    /// The **Provider** reported the dominant speaker of the live **Call**: remote lines from
    /// now on carry that **Participant**'s name.
    pub(crate) fn note_transcript_speaker(&mut self, dominant: Option<&str>) {
        let position = self.call_transcripts.tap.position_ms();
        let Some(whole_call) = self.whole_call_mut() else {
            return;
        };
        let name = dominant.and_then(|id| {
            whole_call
                .consents
                .iter()
                .find(|consent| consent.participant_id == id)
                .map(|consent| consent.display_name.clone())
        });
        if whole_call.speakers.last().map(|(_, last)| last) != Some(&name) {
            whole_call.speakers.push((position, name));
        }
    }

    /// The remote side runs exactly while every remote **Participant** agreed. The microphone
    /// counts with *Own voice*, with «Rückfall auf eigene Stimme», or while the remote side runs.
    pub(super) fn sync_remote_transcript_capture(&mut self) {
        let position = self.call_transcripts.tap.position_ms();
        let fallback = self.transcript_own_voice_fallback();
        let Some(capture) = self.call_transcripts.capture.as_mut() else {
            return;
        };
        let allowed = capture
            .whole_call
            .as_ref()
            .is_some_and(WholeCall::allows_remote);
        let own = capture.whole_call.is_none() || fallback || allowed;
        let open = capture
            .own_windows
            .last_mut()
            .filter(|(_, end)| end.is_none());
        match (own, open) {
            (true, None) => capture.own_windows.push((position, None)),
            (false, Some(window)) => window.1 = Some(position),
            _ => {}
        }
        if allowed {
            self.call_transcripts.remote_tap.start();
        } else {
            self.call_transcripts.remote_tap.stop();
        }
    }
}

#[cfg(test)]
mod meeting_tests;
#[cfg(test)]
mod tests;
