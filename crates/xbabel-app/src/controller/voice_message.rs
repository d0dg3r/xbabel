//! Voice messages of the open **Conversation**: record, listen, discard and send
//! (teams-engine-upstream-wave-3 11). Nothing is sent without a click: a recording that ends
//! by itself waits. Playing one, received or not sent yet, is in `player`.

use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Duration;

use super::*;
use xbabel_core::{DeviceChoice, VoiceClip};

mod player;
pub(crate) use player::{VOICE_DRAFT, VoiceButton};

/// How many levels the composer paints, the newest last.
const LEVELS: usize = 48;

/// The start of the address of an own recording that still lies on this side.
const OWN_CLIP_PREFIX: &str = "own-voice:";

/// A sent clip stays playable until the **Provider**'s copy brings its own address.
const SENT_CLIPS_KEPT: usize = 4;

/// The microphone and the speaker for voice messages. Tests supply a stand-in. No call waits.
pub trait VoiceComputer {
    /// Opens the microphone. What goes wrong is the result of the recording.
    fn record(&mut self, microphone: DeviceChoice) -> Box<dyn VoiceTake>;

    /// Plays a whole recording file from `from` on.
    fn play(
        &mut self,
        recording: Arc<[u8]>,
        from: Duration,
        speaker: DeviceChoice,
    ) -> Box<dyn VoicePlayback>;
}

/// One running recording. Dropped, the microphone closes and nothing is kept.
pub trait VoiceTake {
    fn elapsed(&self) -> Duration;
    /// How loud it is now, from 0 to 1.
    fn level(&self) -> f32;
    /// It ended by itself: the longest time is over or the microphone failed.
    fn ended(&self) -> bool;
    /// Closes the microphone; the file follows from [`Self::clip`].
    fn stop(&mut self);
    /// The finished file, once, after [`Self::stop`]; `None` while it is being written.
    fn clip(&mut self) -> Option<Result<VoiceClip, String>>;
}

/// One recording that plays. Dropped, it stops.
pub trait VoicePlayback {
    fn set_paused(&self, paused: bool);
    fn paused(&self) -> bool;
    fn seek(&self, to: Duration);
    fn position(&self) -> Duration;
    /// `None` until the file is read.
    fn length(&self) -> Option<Duration>;
    fn ended(&self) -> bool;
    fn failed(&self) -> bool;
}

/// What the composer shows in place of its text field.
#[derive(Debug, Clone, PartialEq)]
pub enum VoiceComposer {
    Recording {
        time: String,
        levels: Vec<f32>,
    },
    /// The microphone is closed, the file is being written.
    Finishing,
    /// The recording waits for a click. It plays under the address [`VOICE_DRAFT`].
    Ready {
        seconds: u32,
    },
}

/// A row of the lists: ids can repeat across **Account**s.
type Row = (AccountId, String);

enum Step {
    Recording(Box<dyn VoiceTake>, VecDeque<f32>),
    /// `send` once the click on «Senden» came.
    Finishing {
        take: Box<dyn VoiceTake>,
        send: bool,
    },
    Ready(VoiceClip),
}

struct Draft {
    row: Row,
    step: Step,
}

#[derive(Default)]
pub(super) struct VoiceMessages {
    computer: Option<Box<dyn VoiceComputer>>,
    draft: Option<Draft>,
    /// The last recording of this row gave no file.
    failed_in: Option<Row>,
    sent: VecDeque<(String, VoiceClip)>,
    player: player::Player,
    /// The shell's timer runs; see [`HubController::claim_voice_timer`].
    timer_runs: bool,
}

/// The address of the clip of the **PendingMessage** `local_id`.
pub(super) fn own_clip_url(local_id: &str) -> String {
    format!("{OWN_CLIP_PREFIX}{local_id}")
}

/// `1:05`
fn clock(time: Duration) -> String {
    let seconds = time.as_secs();
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

impl HubController {
    /// Installs the microphone and the speaker. Without them no voice message is offered.
    pub fn install_voice_computer(&mut self, computer: Box<dyn VoiceComputer>) {
        self.voice_messages.computer = Some(computer);
    }

    /// The open **Conversation** while the user sees it. A **Channel** has no voice messages.
    fn voice_row(&self) -> Option<Row> {
        matches!(self.section, HubSection::Chats | HubSection::Groups)
            .then(|| self.open_row())
            .flatten()
    }

    /// Whether the composer shows the microphone: the **Provider** takes voice messages here,
    /// and the composer is not on an edit or a reply.
    pub fn offers_voice_message(&self) -> bool {
        self.voice_messages.computer.is_some()
            && self.open_composer_bar().is_none()
            && self
                .voice_row()
                .is_some_and(|(_, id)| self.open_message_action_support(&id).voice_message)
    }

    /// What the composer shows in place of its text field; `None` leaves the text field.
    pub fn voice_composer(&self) -> Option<VoiceComposer> {
        let draft = self.voice_messages.draft.as_ref()?;
        if self.voice_row().as_ref() != Some(&draft.row) {
            return None;
        }
        Some(match &draft.step {
            Step::Recording(take, levels) => VoiceComposer::Recording {
                time: clock(take.elapsed()),
                levels: levels.iter().copied().collect(),
            },
            Step::Finishing { .. } => VoiceComposer::Finishing,
            Step::Ready(clip) => VoiceComposer::Ready {
                seconds: clip.seconds,
            },
        })
    }

    /// The sentence above the composer after a recording that gave no file.
    pub fn voice_notice(&self) -> Option<chats::StreamBar> {
        let failed = self.voice_messages.failed_in.as_ref()?;
        (self.voice_row().as_ref() == Some(failed)).then(|| chats::StreamBar {
            text: self.voice_no_sound_text().to_owned(),
            button: self.voice_notice_close_label(),
        })
    }

    pub fn close_voice_notice(&mut self) {
        self.voice_messages.failed_in = None;
    }

    /// The click on the microphone, and «Neu aufnehmen»: the recording before is discarded.
    pub fn start_voice_recording(&mut self) {
        if !self.offers_voice_message() || self.voice_records() {
            return;
        }
        let Some(row) = self.voice_row() else {
            return;
        };
        self.discard_voice_recording();
        self.stop_voice_player();
        self.voice_messages.failed_in = None;
        let microphone = self.hub_call_devices().microphone;
        let Some(computer) = &mut self.voice_messages.computer else {
            return;
        };
        let step = Step::Recording(computer.record(microphone), VecDeque::new());
        self.voice_messages.draft = Some(Draft { row, step });
    }

    fn voice_records(&self) -> bool {
        self.voice_messages
            .draft
            .as_ref()
            .is_some_and(|draft| !matches!(draft.step, Step::Ready(_)))
    }

    /// «Stopp»: the recording waits to be heard, sent or discarded.
    pub fn stop_voice_recording(&mut self) {
        self.finish_voice_recording(false);
    }

    /// «Verwerfen»: the microphone closes, nothing is kept.
    pub fn discard_voice_recording(&mut self) {
        self.voice_messages.draft = None;
        self.voice_messages.player.forget(VOICE_DRAFT);
    }

    /// «Senden», from the running recording or after listening.
    pub fn send_voice_message(&mut self) {
        match self.voice_messages.draft.take() {
            Some(Draft {
                row,
                step: Step::Ready(clip),
            }) => {
                self.voice_messages.player.forget(VOICE_DRAFT);
                self.queue_voice_message(&row.0, &row.1, clip);
            }
            draft => {
                self.voice_messages.draft = draft;
                self.finish_voice_recording(true);
            }
        }
    }

    fn finish_voice_recording(&mut self, now_send: bool) {
        let Some(mut draft) = self.voice_messages.draft.take() else {
            return;
        };
        draft.step = match draft.step {
            Step::Recording(mut take, _) => {
                take.stop();
                let send = now_send;
                Step::Finishing { take, send }
            }
            Step::Finishing { take, send } => {
                let send = send || now_send;
                Step::Finishing { take, send }
            }
            ready @ Step::Ready(_) => ready,
        };
        self.voice_messages.draft = Some(draft);
        self.take_voice_file();
    }

    /// Whether something on the screen moves by itself: a recording, its file, or a player.
    pub fn voice_messages_move(&self) -> bool {
        self.voice_records() || self.voice_messages.player.moves()
    }

    /// `true` when the shell must start its timer: none runs yet.
    pub fn claim_voice_timer(&mut self) -> bool {
        !std::mem::replace(&mut self.voice_messages.timer_runs, true)
    }

    /// Whether the timer goes on; `false` gives it back.
    pub fn keep_voice_timer(&mut self) -> bool {
        self.voice_messages.timer_runs = self.voice_messages_move();
        self.voice_messages.timer_runs
    }

    /// Several times a second while [`Self::voice_messages_move`], and every tick. `true` when
    /// the window must be painted.
    pub fn poll_voice_messages(&mut self) -> bool {
        let moved = self.voice_messages_move();
        self.leave_voice_row();
        let mut over = false;
        if let Some(Draft {
            step: Step::Recording(take, levels),
            ..
        }) = &mut self.voice_messages.draft
        {
            over = take.ended();
            levels.push_back(take.level());
            if levels.len() > LEVELS {
                levels.pop_front();
            }
        }
        if over {
            self.finish_voice_recording(false);
        } else {
            self.take_voice_file();
        }
        self.voice_messages.player.poll();
        moved
    }

    /// The **Conversation** was left: its microphone closes and its player stops. A recording
    /// the user already sent still goes out.
    fn leave_voice_row(&mut self) {
        let row = self.voice_row();
        let keeps = |draft: &Draft| {
            Some(&draft.row) == row.as_ref()
                || matches!(draft.step, Step::Finishing { send: true, .. })
        };
        if self
            .voice_messages
            .draft
            .as_ref()
            .is_some_and(|draft| !keeps(draft))
        {
            self.voice_messages.draft = None;
        }
        if self.voice_messages.failed_in != row {
            self.voice_messages.failed_in = None;
        }
        self.voice_messages.player.leave_row(row.as_ref());
    }

    fn take_voice_file(&mut self) {
        let Some(Draft {
            row,
            step: Step::Finishing { take, send },
        }) = &mut self.voice_messages.draft
        else {
            return;
        };
        let Some(file) = take.clip() else {
            return;
        };
        let (row, send) = (row.clone(), *send);
        self.voice_messages.draft = None;
        match file {
            Ok(clip) if send => self.queue_voice_message(&row.0, &row.1, clip),
            Ok(clip) => {
                let step = Step::Ready(clip);
                self.voice_messages.draft = Some(Draft { row, step });
            }
            Err(error) => {
                xbabel_core::diagnostics::record_break(
                    "voice-message",
                    xbabel_core::diagnostics::BreakClass::ExpectedInput,
                    error,
                    "voice-recording-without-file",
                );
                self.voice_messages.failed_in = Some(row);
            }
        }
    }

    /// A sent clip keeps its local address until the **Provider**'s copy replaces the line.
    pub(super) fn keep_sent_clip(&mut self, local_id: &str, clip: VoiceClip) {
        let sent = &mut self.voice_messages.sent;
        sent.push_back((own_clip_url(local_id), clip));
        if sent.len() > SENT_CLIPS_KEPT {
            sent.pop_front();
        }
    }

    /// The bytes of a recording that lies on this side.
    fn own_clip(&self, url: &str) -> Option<Arc<[u8]>> {
        if url == VOICE_DRAFT {
            return match &self.voice_messages.draft.as_ref()?.step {
                Step::Ready(clip) => Some(Arc::clone(&clip.bytes)),
                _ => None,
            };
        }
        let local_id = url.strip_prefix(OWN_CLIP_PREFIX)?;
        self.pending_clip(local_id)
            .or_else(|| {
                let mut sent = self.voice_messages.sent.iter();
                sent.find(|(kept, _)| kept == url).map(|(_, clip)| clip)
            })
            .map(|clip| Arc::clone(&clip.bytes))
    }
}
