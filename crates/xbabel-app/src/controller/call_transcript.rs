//! A **Transcript** of a native **Call** (ADR-0036): the cockpit control, the capture of the
//! microphone, the speech run after the **Call** off the **Hub** tick, and the **Transcript**s
//! at the **Conversation** of the **Call**. The audio stays in memory and is dropped after the run.

use super::*;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use xbabel_core::{CallAudioTap, Transcript, TranscriptSegment, TranscriptSide};
use xbabel_transcribe::{ModelStatus, SpeechSegment, TranscribeRequest, Transcriber};

/// The **Call** a capture belongs to.
struct Capture {
    account_id: AccountId,
    conversation_id: String,
    call_started_epoch_secs: Option<i64>,
    /// *Whole call* was chosen: the consent of each remote **Participant**.
    whole_call: Option<consent::WholeCall>,
    /// When the microphone counts, in ms on the capture clock; an open end runs on. Without
    /// «Rückfall auf eigene Stimme» *Whole call* counts it only while every remote
    /// **Participant** agreed.
    own_windows: Vec<(u64, Option<u64>)>,
}

type JobOutcome = Arc<Mutex<Option<Result<Vec<TranscriptSegment>, String>>>>;

/// One speech run after a **Call**, on its own thread.
struct Job {
    call: Capture,
    progress: Arc<AtomicU8>,
    outcome: JobOutcome,
}

/// A finished capture that waits for «Jetzt schreiben» («Nur auf Klick»). The audio stays in
/// memory only.
struct WaitingRun {
    call: Capture,
    sides: Vec<(TranscriptSide, TranscribeRequest)>,
    speakers: Vec<(u64, Option<String>)>,
}

/// Capture, runs and stored **Transcript**s of the **Hub**.
pub(crate) struct CallTranscripts {
    tap: Box<dyn CallAudioTap>,
    /// The remote side, on the clock of `tap`; on only while every remote **Participant** agreed.
    remote_tap: Box<dyn CallAudioTap>,
    transcriber: Arc<dyn Transcriber>,
    capture: Option<Capture>,
    jobs: Vec<Job>,
    waiting: Vec<WaitingRun>,
    stored: Vec<Transcript>,
    /// Finished **Transcript**s the store refused, with a stand-in id below zero; the tick
    /// retries their save.
    unsaved: Vec<Transcript>,
    /// **Account** and **Conversation** of each **Transcript** stored since the last notice.
    ready: Vec<(AccountId, String)>,
    /// The **Call** whose «Startmodus» is applied: its **Account** and start.
    start_mode_call: Option<(AccountId, Option<i64>)>,
}

impl CallTranscripts {
    /// The engine's microphone tap and whisper.cpp, with the **Transcript**s already stored.
    pub(crate) fn new(stored: Vec<Transcript>) -> Self {
        Self {
            tap: Box::new(xbabel_teams::transcript_tap::EngineMicrophoneTap::default()),
            remote_tap: Box::new(xbabel_teams::transcript_tap::EngineRemoteTap::default()),
            transcriber: Arc::new(xbabel_transcribe::WhisperTranscriber),
            capture: None,
            jobs: Vec::new(),
            waiting: Vec::new(),
            stored,
            unsaved: Vec::new(),
            ready: Vec::new(),
            start_mode_call: None,
        }
    }
}

/// The cockpit «Transkript» control.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallTranscriptControl {
    pub label: String,
    /// The microphone is captured now.
    pub running: bool,
    /// «Ganzer Call», offered before capture when the **Provider** lists remote **Participant**s.
    pub whole_call_label: Option<String>,
}

/// One stored **Transcript** as the **Conversation** shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranscriptCard {
    pub id: i64,
    pub heading: String,
    /// `mm:ss Ich: text`, one per segment.
    pub lines: Vec<String>,
    /// The store refused it: it lives only in this **Hub** until a retry saves it.
    pub unsaved: bool,
}

/// What the **Conversation** of a **Call** shows of its **Transcript**s.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConversationTranscripts {
    /// A speech run for this **Conversation** that is still going.
    pub progress: Option<String>,
    /// «Jetzt schreiben», while a finished **Call** waits for the click.
    pub write_now: Option<String>,
    /// Beside «Jetzt schreiben»: the waiting audio is lost when xbabel quits.
    pub write_now_hint: Option<String>,
    pub cards: Vec<TranscriptCard>,
}

impl HubController {
    /// The cockpit control, when a native **Call** is connected, transcription is on and the
    /// chosen model is ready.
    pub fn call_transcript_control(&self) -> Option<CallTranscriptControl> {
        let banner = self.call.call_banner.as_ref()?;
        if banner.state != CallState::Connected
            || !self.transcription_enabled()
            || !self.transcript_account_allowed(&banner.account_id)
        {
            return None;
        }
        let capturing = self.call_transcripts.capture.is_some();
        if !capturing && self.transcript_model_status(self.transcript_model()) != ModelStatus::Ready
        {
            return None;
        }
        // At the four-hour cap the tap stopped by itself: nothing is captured any more, and a
        // click writes what was captured.
        let capped = capturing && self.call_transcripts.tap.reached_cap();
        let running = capturing && !capped;
        let label = if capped {
            self.call_transcript_cap_label()
        } else if running {
            self.call_transcript_running_label()
        } else {
            self.call_transcript_start_label()
        };
        let whole_call_label = (!capturing && self.transcript_has_remote_participants())
            .then(|| self.call_transcript_whole_call_label().into());
        Some(CallTranscriptControl {
            label: label.into(),
            running,
            whole_call_label,
        })
    }

    /// Starts capturing the microphone, or stops it and writes the **Transcript**.
    pub fn toggle_call_transcript(&mut self) {
        if self.call_transcripts.capture.is_some() {
            self.finish_call_transcript();
            return;
        }
        self.begin_call_transcript(None);
    }

    /// Starts the microphone tap for the connected **Call**: *Own voice*, or the fallback of
    /// *Whole call* until every remote **Participant** agreed.
    fn begin_call_transcript(&mut self, whole_call: Option<consent::WholeCall>) {
        if self.call_transcripts.capture.is_some() || self.call_transcript_control().is_none() {
            return;
        }
        let Some(banner) = self.call.call_banner.as_ref() else {
            return;
        };
        self.call_transcripts.capture = Some(Capture {
            account_id: banner.account_id.clone(),
            conversation_id: self
                .call
                .active_call_conversation_id
                .clone()
                .unwrap_or_default(),
            call_started_epoch_secs: self.call.call_started_epoch_secs,
            whole_call,
            own_windows: Vec::new(),
        });
        drop(self.call_transcripts.remote_tap.take());
        self.call_transcripts.tap.start();
        self.sync_remote_transcript_capture();
    }

    /// The **Call** ended: the capture goes to a speech run off the **Hub** tick.
    pub(crate) fn finish_call_transcript(&mut self) {
        let Some(call) = self.call_transcripts.capture.take() else {
            return;
        };
        self.call_transcripts.tap.stop();
        self.call_transcripts.remote_tap.stop();
        let own = own_voice_in_windows(self.call_transcripts.tap.take(), &call.own_windows);
        let remote = self.call_transcripts.remote_tap.take();
        let model = self.transcript_model();
        if (own.is_empty() && remote.is_empty())
            || self.transcript_model_status(model) != ModelStatus::Ready
        {
            return;
        }
        let Some(model_file) = self.transcript_model_file(model) else {
            return;
        };
        let request = |samples| TranscribeRequest {
            model_file: model_file.clone(),
            language: self.transcript_run_language(),
            gpu: self.transcript_run_gpu(),
            threads: self.transcript_run_threads(),
            samples,
        };
        let sides: Vec<(TranscriptSide, TranscribeRequest)> =
            [(TranscriptSide::Own, own), (TranscriptSide::Remote, remote)]
                .into_iter()
                .filter(|(_, samples)| !samples.is_empty())
                .map(|(side, samples)| (side, request(samples)))
                .collect();
        let speakers = call
            .whole_call
            .as_ref()
            .map(|whole_call| whole_call.speakers.clone())
            .unwrap_or_default();
        let run = WaitingRun {
            call,
            sides,
            speakers,
        };
        if self.transcript_write_mode() == TranscriptWriteMode::OnClick {
            self.call_transcripts.waiting.push(run);
        } else {
            self.spawn_transcript_run(run);
        }
    }

    /// «Jetzt schreiben» at the **Conversation**: the waiting **Call**s of it go to their speech
    /// run.
    pub fn write_transcript_now(&mut self, conversation_id: &str) {
        let (now, later): (Vec<WaitingRun>, Vec<WaitingRun>) =
            std::mem::take(&mut self.call_transcripts.waiting)
                .into_iter()
                .partition(|run| run.call.conversation_id == conversation_id);
        self.call_transcripts.waiting = later;
        for run in now {
            self.spawn_transcript_run(run);
        }
    }

    /// The speech run of one finished capture, on its own thread off the **Hub** tick.
    fn spawn_transcript_run(&mut self, run: WaitingRun) {
        let WaitingRun {
            call,
            sides,
            speakers,
        } = run;
        let progress = Arc::new(AtomicU8::new(0));
        let outcome = JobOutcome::default();
        let transcriber = Arc::clone(&self.call_transcripts.transcriber);
        let (run_progress, run_outcome) = (Arc::clone(&progress), Arc::clone(&outcome));
        let spawned = std::thread::Builder::new()
            .name("call-transcript".into())
            .spawn(move || {
                let sink: xbabel_transcribe::ProgressSink =
                    Arc::new(move |percent| run_progress.store(percent, Ordering::Relaxed));
                let result = transcribe_sides(transcriber.as_ref(), sides, &speakers, &sink);
                *run_outcome.lock().unwrap_or_else(|err| err.into_inner()) = Some(result);
            });
        if spawned.is_ok() {
            self.call_transcripts.jobs.push(Job {
                call,
                progress,
                outcome,
            });
        }
    }

    /// Transcription turned off: stop capture and drop the audio, also of a **Call** that waits
    /// for «Jetzt schreiben». A speech run already going is forgotten: its result is never
    /// stored, and its audio goes with its thread when the run returns.
    pub(crate) fn drop_call_transcript(&mut self) {
        self.call_transcripts.waiting.clear();
        self.call_transcripts.jobs.clear();
        self.drop_call_capture(None);
    }

    /// Stops a running capture and drops its audio; with `account_id`, only a capture of that
    /// **Account**.
    pub(super) fn drop_call_capture(&mut self, account_id: Option<&AccountId>) {
        let capture = self.call_transcripts.capture.as_ref();
        if capture.is_none_or(|capture| account_id.is_some_and(|id| *id != capture.account_id)) {
            return;
        }
        self.call_transcripts.capture = None;
        self.call_transcripts.tap.stop();
        drop(self.call_transcripts.tap.take());
        self.call_transcripts.remote_tap.stop();
        drop(self.call_transcripts.remote_tap.take());
    }

    /// Stores finished speech runs. `true` when something visible changed.
    pub fn poll_call_transcripts(&mut self) -> bool {
        self.apply_transcript_start_mode();
        self.note_transcript_newcomers();
        let mut changed = self.retry_unsaved_transcripts();
        let jobs = std::mem::take(&mut self.call_transcripts.jobs);
        changed |= !jobs.is_empty();
        for job in jobs {
            let finished = job
                .outcome
                .lock()
                .unwrap_or_else(|err| err.into_inner())
                .take();
            match finished {
                None => self.call_transcripts.jobs.push(job),
                Some(Ok(segments)) => self.store_transcript(job.call, segments),
                Some(Err(_)) => record_failed_speech_run(),
            }
        }
        changed
    }

    /// The first tick of a connected **Call** where the control is offered applies «Startmodus»
    /// once. A capture the user already started stays as it is. «Ganzer Call» waits for the
    /// **Provider** to report **Participant**s (Jitsi reports its tiles after `Connected`), and
    /// still only prepares the request.
    fn apply_transcript_start_mode(&mut self) {
        let Some(banner) = self.call.call_banner.as_ref() else {
            return;
        };
        let this_call = (banner.account_id.clone(), self.call.call_started_epoch_secs);
        if self.call_transcripts.start_mode_call.as_ref() == Some(&this_call)
            || self.call_transcript_control().is_none()
        {
            return;
        }
        if self.call_transcripts.capture.is_none() {
            match self.transcript_start_mode() {
                TranscriptStartMode::Off => {}
                TranscriptStartMode::OwnVoice => self.begin_call_transcript(None),
                TranscriptStartMode::WholeCall => self.start_whole_call_transcript(),
            }
        }
        let waits_for_tiles = self.transcript_start_mode() == TranscriptStartMode::WholeCall
            && self.call_transcripts.capture.is_none();
        if !waits_for_tiles {
            self.call_transcripts.start_mode_call = Some(this_call);
        }
    }

    /// Stores the merged lines of both sides. The audio is already gone.
    fn store_transcript(&mut self, call: Capture, segments: Vec<TranscriptSegment>) {
        let mut transcript = Transcript {
            id: 0,
            account_id: call.account_id,
            conversation_id: call.conversation_id,
            call_started_epoch_secs: call.call_started_epoch_secs,
            segments,
            consents: call
                .whole_call
                .map(|whole_call| whole_call.consents)
                .unwrap_or_default(),
        };
        match self.store.save_transcript(&transcript) {
            Ok(id) => self.keep_saved_transcript(transcript, id),
            Err(err) => {
                self.note_failed_write("save_transcript", &err);
                let lowest = self.call_transcripts.unsaved.iter().map(|t| t.id).min();
                transcript.id = lowest.unwrap_or(0).min(0) - 1;
                self.call_transcripts.unsaved.push(transcript);
            }
        }
    }

    fn keep_saved_transcript(&mut self, mut transcript: Transcript, id: i64) {
        transcript.id = id;
        self.call_transcripts.ready.push((
            transcript.account_id.clone(),
            transcript.conversation_id.clone(),
        ));
        self.call_transcripts.stored.push(transcript);
    }

    /// Saves the **Transcript**s the store refused before. `true` when one got saved.
    fn retry_unsaved_transcripts(&mut self) -> bool {
        let unsaved = std::mem::take(&mut self.call_transcripts.unsaved);
        let mut saved = false;
        for transcript in unsaved {
            match self.store.save_transcript(&transcript) {
                Ok(id) => {
                    self.keep_saved_transcript(transcript, id);
                    saved = true;
                }
                Err(_) => self.call_transcripts.unsaved.push(transcript),
            }
        }
        saved
    }

    /// `mm:ss Ich: text` (`h:mm:ss` from the first hour on).
    fn transcript_line(&self, segment: &TranscriptSegment) -> String {
        let seconds = segment.offset_ms / 1000;
        let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
        let time = if hours > 0 {
            format!("{hours}:{minutes:02}:{seconds:02}")
        } else {
            format!("{minutes:02}:{seconds:02}")
        };
        let side = match (segment.side, segment.speaker.as_deref()) {
            (TranscriptSide::Own, _) => self.transcript_own_side_label(),
            (TranscriptSide::Remote, Some(speaker)) => speaker,
            (TranscriptSide::Remote, None) => self.transcript_remote_side_label(),
        };
        format!("{time} {side}: {}", segment.text)
    }

    /// The **Transcript**s and a running speech run of one **Conversation**.
    pub fn conversation_transcripts(&self, conversation_id: &str) -> ConversationTranscripts {
        let progress = self
            .call_transcripts
            .jobs
            .iter()
            .find(|job| job.call.conversation_id == conversation_id)
            .map(|job| self.call_transcript_progress_label(job.progress.load(Ordering::Relaxed)));
        let cards = self
            .call_transcripts
            .stored
            .iter()
            .chain(&self.call_transcripts.unsaved)
            .filter(|transcript| transcript.conversation_id == conversation_id)
            .map(|transcript| {
                let when = transcript
                    .call_started_epoch_secs
                    .and_then(|secs| Local.timestamp_opt(secs, 0).single())
                    .map(|time| time.format("%d.%m.%Y %H:%M").to_string());
                let unsaved = transcript.id < 0;
                let mut heading = self.transcript_heading(when.as_deref());
                if unsaved {
                    heading = format!("{heading} · {}", self.transcript_unsaved_mark());
                }
                TranscriptCard {
                    id: transcript.id,
                    heading,
                    lines: transcript
                        .segments
                        .iter()
                        .map(|segment| self.transcript_line(segment))
                        .collect(),
                    unsaved,
                }
            })
            .collect();
        let waiting = self
            .call_transcripts
            .waiting
            .iter()
            .any(|run| run.call.conversation_id == conversation_id);
        ConversationTranscripts {
            progress,
            write_now: waiting.then(|| self.transcript_write_now_label().into()),
            write_now_hint: waiting.then(|| self.transcript_write_now_hint().into()),
            cards,
        }
    }

    /// A **Transcript** as plain text, for the clipboard.
    pub fn transcript_copy_text(&self, id: i64) -> Option<String> {
        let transcript = self
            .call_transcripts
            .stored
            .iter()
            .chain(&self.call_transcripts.unsaved)
            .find(|transcript| transcript.id == id)?;
        let lines: Vec<String> = transcript
            .segments
            .iter()
            .map(|segment| self.transcript_line(segment))
            .collect();
        Some(lines.join("\n"))
    }

    /// Every stored **Transcript**, oldest first.
    pub(super) fn stored_transcripts(&self) -> &[Transcript] {
        &self.call_transcripts.stored
    }

    /// Deletes a **Transcript** from the store and the **Conversation**.
    pub fn delete_transcript(&mut self, id: i64) -> Result<(), StoreError> {
        if id < 0 {
            self.call_transcripts
                .unsaved
                .retain(|transcript| transcript.id != id);
            return Ok(());
        }
        self.store.delete_transcript(id)?;
        self.call_transcripts
            .stored
            .retain(|transcript| transcript.id != id);
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn use_call_audio_tap(&mut self, tap: Box<dyn CallAudioTap>) {
        self.call_transcripts.tap = tap;
    }

    #[cfg(test)]
    pub(crate) fn use_remote_call_audio_tap(&mut self, tap: Box<dyn CallAudioTap>) {
        self.call_transcripts.remote_tap = tap;
    }

    #[cfg(test)]
    pub(crate) fn use_transcriber(&mut self, transcriber: Arc<dyn Transcriber>) {
        self.call_transcripts.transcriber = transcriber;
    }
}

/// The microphone samples inside `windows`, silence outside; nothing when it never counted.
/// One error **DiagnosticEvent** for a speech run that ended with an error. The transcriber's
/// own text stays out of the log.
fn record_failed_speech_run() {
    xbabel_core::diagnostics::record(xbabel_core::diagnostics::DiagnosticEvent {
        level: xbabel_core::diagnostics::DiagnosticLevel::Error,
        subsystem: "xbabel_app",
        message: "speech run failed".to_string(),
        provider: None,
        account: None,
        code: Some("transcribe".to_string()),
        host: None,
    });
}

fn own_voice_in_windows(mut samples: Vec<i16>, windows: &[(u64, Option<u64>)]) -> Vec<i16> {
    if windows.is_empty() {
        return Vec::new();
    }
    let index = |ms: u64| usize::try_from(ms * 16).unwrap_or(usize::MAX);
    let mut counted = vec![false; samples.len()];
    for (from, to) in windows {
        let end = to.map_or(samples.len(), index).min(samples.len());
        for flag in counted.iter_mut().take(end).skip(index(*from)) {
            *flag = true;
        }
    }
    for (sample, counted) in samples.iter_mut().zip(counted) {
        if !counted {
            *sample = 0;
        }
    }
    samples
}

/// Runs the speech model once per side and merges the lines by their time from the start of
/// capture; both sides share that clock. A remote line carries the dominant speaker at its
/// start, from `speakers`.
fn transcribe_sides(
    transcriber: &dyn Transcriber,
    sides: Vec<(TranscriptSide, TranscribeRequest)>,
    speakers: &[(u64, Option<String>)],
    sink: &xbabel_transcribe::ProgressSink,
) -> Result<Vec<TranscriptSegment>, String> {
    let speaker_at = |offset_ms: u64| {
        speakers
            .iter()
            .rev()
            .find(|(from, _)| *from <= offset_ms)
            .and_then(|(_, name)| name.clone())
    };
    let mut merged = Vec::new();
    for (side, request) in sides {
        let segments: Vec<SpeechSegment> = transcriber.transcribe(request, Arc::clone(sink))?;
        merged.extend(segments.into_iter().map(|segment| {
            TranscriptSegment {
                offset_ms: segment.start_ms,
                side,
                speaker: (side == TranscriptSide::Remote)
                    .then(|| speaker_at(segment.start_ms))
                    .flatten(),
                text: segment.text,
            }
        }));
    }
    merged.sort_by_key(|segment| segment.offset_ms);
    Ok(merged)
}

mod consent;
mod ready;
pub use consent::TranscriptConsentView;
#[cfg(test)]
pub(crate) mod fixture;
#[cfg(test)]
mod ready_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod unsaved_tests;
