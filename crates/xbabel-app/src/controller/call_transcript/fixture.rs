//! A **Hub** in a connected native **Call** with a stand-in microphone tap and a stand-in
//! transcriber, for the controller tests and the `ui_*.rs` wiring tests. No model is loaded.

use super::*;
use std::sync::mpsc;
use xbabel_core::{CallTile, Participant};
use xbabel_store::SqliteHubStore;
use xbabel_transcribe::{ProgressSink, TranscriptModel};

/// The engine tap as the test sees it: whether it runs and what it holds.
#[derive(Default)]
pub(crate) struct TapLog {
    pub(crate) on: bool,
    pub(crate) samples: Vec<i16>,
    /// The tap reached its four-hour cap.
    pub(crate) full: bool,
}

pub(crate) struct StandInTap(Arc<Mutex<TapLog>>);

impl CallAudioTap for StandInTap {
    fn start(&mut self) {
        self.0.lock().unwrap().on = true;
    }

    fn stop(&mut self) {
        self.0.lock().unwrap().on = false;
    }

    fn take(&mut self) -> Vec<i16> {
        std::mem::take(&mut self.0.lock().unwrap().samples)
    }

    fn position_ms(&self) -> u64 {
        self.0.lock().unwrap().samples.len() as u64 / 16
    }

    fn reached_cap(&self) -> bool {
        self.0.lock().unwrap().full
    }
}

/// Returns two fixed segments. With a gate it reports 40 % and waits for the test.
pub(crate) struct StandInTranscriber {
    pub(crate) gate: Option<Mutex<mpsc::Receiver<()>>>,
}

impl Transcriber for StandInTranscriber {
    fn transcribe(
        &self,
        request: TranscribeRequest,
        progress: ProgressSink,
    ) -> Result<Vec<SpeechSegment>, String> {
        assert!(!request.samples.is_empty(), "the run got no audio");
        if let Some(gate) = &self.gate {
            progress(40);
            let _ = gate.lock().unwrap().recv();
        }
        Ok(vec![
            SpeechSegment {
                start_ms: 0,
                end_ms: 1_200,
                text: "Hallo Ada".into(),
            },
            SpeechSegment {
                start_ms: 65_000,
                end_ms: 66_000,
                text: "Bis morgen".into(),
            },
        ])
    }
}

/// Echoes each side: one segment `Ton <first sample>` starting at `first sample × 100` ms.
pub(crate) struct SampleEcho;

impl Transcriber for SampleEcho {
    fn transcribe(
        &self,
        request: TranscribeRequest,
        _progress: ProgressSink,
    ) -> Result<Vec<SpeechSegment>, String> {
        let first = request.samples.first().copied().unwrap_or_default();
        Ok(vec![SpeechSegment {
            start_ms: u64::from(first.unsigned_abs()) * 100,
            end_ms: u64::from(first.unsigned_abs()) * 100 + 500,
            text: format!("Ton {first}"),
        }])
    }
}

pub(crate) struct LiveCall {
    pub(crate) account_id: AccountId,
}

impl CallProvider for LiveCall {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn call_state(&self) -> Option<CallState> {
        Some(CallState::Connected)
    }

    fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Ok(())
    }

    fn answer(&mut self) -> Result<(), ProviderError> {
        Ok(())
    }

    fn reject(&mut self) -> Result<(), ProviderError> {
        Ok(())
    }

    fn hangup(&mut self) -> Result<(), ProviderError> {
        Ok(())
    }

    fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
        Ok(())
    }
}

/// Stand-in hasher: the file holds its own digest as text.
pub(crate) struct DigestInFile;

impl xbabel_transcribe::FileHasher for DigestInFile {
    fn sha256_hex(&self, path: &std::path::Path) -> std::io::Result<String> {
        Ok(std::fs::read_to_string(path)?.trim().to_string())
    }
}

pub(crate) struct InCall {
    pub(crate) hub: HubController,
    pub(crate) tap: Arc<Mutex<TapLog>>,
    /// The remote side of the **Call**.
    pub(crate) remote: Arc<Mutex<TapLog>>,
    pub(crate) account_id: AccountId,
    /// What the Jitsi stand-in posted into the **MeetingChat**.
    pub(crate) meeting_chat: Arc<Mutex<Vec<String>>>,
    pub(crate) _models: tempfile::TempDir,
}

pub(crate) fn work() -> AccountId {
    AccountId("work".into())
}

/// A German **Hub** with transcription on and «Schnell» ready, with stand-in taps and
/// transcriber. No **Call** yet.
fn transcribing_hub(
    config: HubConfig,
    transcriber: impl Transcriber + 'static,
) -> (
    HubController,
    Arc<Mutex<TapLog>>,
    Arc<Mutex<TapLog>>,
    tempfile::TempDir,
) {
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language("de");
    let models = tempfile::tempdir().expect("tempdir");
    let file = models.path().join("ggml-small-q5_1.bin");
    std::fs::write(&file, TranscriptModel::Fast.sha256()).expect("stand-in model");
    hub.use_transcript_file_hasher(Box::new(DigestInFile));
    hub.pick_transcript_model_file(TranscriptModel::Fast, &file)
        .expect("pick");
    hub.set_transcription_enabled(true).expect("turn on");
    let tap = Arc::new(Mutex::new(TapLog::default()));
    hub.use_call_audio_tap(Box::new(StandInTap(Arc::clone(&tap))));
    let remote = Arc::new(Mutex::new(TapLog::default()));
    hub.use_remote_call_audio_tap(Box::new(StandInTap(Arc::clone(&remote))));
    hub.use_transcriber(Arc::new(transcriber));
    (hub, tap, remote, models)
}

fn work_config(account_id: &AccountId) -> HubConfig {
    HubConfig {
        accounts: vec![AccountConfig {
            id: account_id.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    }
}

/// A German **Hub** with transcription on, «Schnell» ready, in a connected **Call** of the
/// **Conversation** `19:ada`.
pub(crate) fn in_call(transcriber: StandInTranscriber) -> InCall {
    let account_id = work();
    let (mut hub, tap, remote, models) = transcribing_hub(work_config(&account_id), transcriber);
    hub.attach_call_provider(Box::new(LiveCall {
        account_id: account_id.clone(),
    }));
    hub.call.active_call_conversation_id = Some("19:ada".into());
    hub.apply_reported_call(account_id.clone(), Some(CallState::Connected));
    InCall {
        hub,
        tap,
        remote,
        account_id,
        meeting_chat: Arc::default(),
        _models: models,
    }
}

/// The 1:1 **Conversation** with Ada.
pub(crate) const ADA_CHAT: &str = "19:ada_me@unq.gbl.spaces";

/// As [`in_call`], but a Teams Org 1:1 **Call** with Ada: her **Call** tile, and the
/// **Conversation** of the **Call** to send the request into and read her replies from.
pub(crate) fn one_to_one(transcriber: impl Transcriber + 'static) -> InCall {
    use std::cell::RefCell;
    use std::rc::Rc;
    use xbabel_teams::org_call::{FakeOrgCallTransport, TeamsOrgLibraryCall};
    use xbabel_teams::org_chat::TeamsOrgLibraryChat;

    let account_id = work();
    let (mut hub, tap, remote, models) = transcribing_hub(work_config(&account_id), transcriber);
    hub.attach_org_library_chat(TeamsOrgLibraryChat::connected(
        account_id.clone(),
        vec![ConversationSummary {
            id: ADA_CHAT.into(),
            account_id: account_id.clone(),
            context: ContextKind::Work,
            kind: ConversationKind::Direct,
            title: "Ada".into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }],
    ));
    let ada = Participant {
        id: "8:orgid:ada".into(),
        display_name: "Ada".into(),
        email: None,
    };
    hub.attach_org_library_call(
        TeamsOrgLibraryCall::connected(
            account_id.clone(),
            FakeOrgCallTransport::recording(Rc::new(RefCell::new(Vec::new()))),
        )
        .with_media_fixture(vec![CallTile { participant: ada }], None),
    );
    hub.refresh_live_inbox();
    hub.place_call(ADA_CHAT).expect("place");
    InCall {
        hub,
        tap,
        remote,
        account_id,
        meeting_chat: Arc::default(),
        _models: models,
    }
}

/// Ada writes `text` into the **Conversation** of the **Call**.
pub(crate) fn ada_writes(call: &mut InCall, id: &str, text: &str) {
    chat_member_writes(call, id, None, text);
}

/// A member of the **Conversation** of the **Call** writes `text`; `sender_id` as the chat
/// service reports it, `None` when it reports none.
pub(crate) fn chat_member_writes(
    call: &mut InCall,
    id: &str,
    sender_id: Option<&str>,
    text: &str,
) {
    use xbabel_teams::teams_engine::chatsvc::{EventKind, MessageEvent};
    let mut line = ChatLine::plain(id, text);
    line.sender_id = sender_id.map(Into::into);
    call.hub
        .apply_live_teams_event(LiveTeamsEvent::OrgRealtimeMessage {
            account_id: call.account_id.clone(),
            event: MessageEvent {
                resource_type: "NewMessage".into(),
                kind: EventKind::NewMessage,
                conversation_id: Some(ADA_CHAT.into()),
                message_id: Some(id.into()),
                received_at: chrono::DateTime::from_timestamp(1_765_300_000, 0).expect("time"),
            },
            line: Some(line),
        });
}

/// Ada reacts with `key` (Teams: `like` is 👍) on the request the **Hub** sent: the chat service
/// reports a `MessageUpdate` of that message, which now carries her reaction.
pub(crate) fn ada_reacts_on_the_request(call: &mut InCall, key: &str) {
    use xbabel_teams::teams_engine::chatsvc::{EventKind, MessageEvent};
    let request = call
        .hub
        .call_chat_lines()
        .into_iter()
        .find(|line| line.from_self)
        .expect("the request was sent");
    let mut line = ChatLine::plain("m-request", request.body).with_from_self(true);
    line.parts.push(xbabel_core::MessagePart::Reaction {
        key: key.into(),
        user_id: Some("ada".into()),
    });
    call.hub
        .apply_live_teams_event(LiveTeamsEvent::OrgRealtimeMessage {
            account_id: call.account_id.clone(),
            event: MessageEvent {
                resource_type: "MessageUpdate".into(),
                kind: EventKind::MessageUpdate,
                conversation_id: Some(ADA_CHAT.into()),
                message_id: Some("m-request".into()),
                received_at: chrono::DateTime::from_timestamp(1_765_300_060, 0).expect("time"),
            },
            line: Some(line),
        });
}

pub(crate) fn ungated() -> StandInTranscriber {
    StandInTranscriber { gate: None }
}

/// Polls like the **Hub** tick until the **Conversation** lists a **Transcript**.
pub(crate) fn wait_for_cards(
    hub: &mut HubController,
    conversation_id: &str,
) -> Vec<TranscriptCard> {
    for _ in 0..500 {
        hub.poll_call_transcripts();
        let cards = hub.conversation_transcripts(conversation_id).cards;
        if !cards.is_empty() {
            return cards;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("no Transcript at {conversation_id}");
}

/// Captures one second of microphone and ends the **Call**.
pub(crate) fn speak_and_hang_up(call: &mut InCall) {
    call.hub.toggle_call_transcript();
    call.tap.lock().unwrap().samples = vec![100; 16_000];
    call.hub.hangup_call(&call.account_id).expect("hangup");
}

/// The Jitsi `CallProvider` stand-in: connected, and records what it posts into the
/// **MeetingChat**.
struct JitsiMeeting {
    account_id: AccountId,
    meeting_chat: Arc<Mutex<Vec<String>>>,
}

impl CallProvider for JitsiMeeting {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn call_state(&self) -> Option<CallState> {
        Some(CallState::Connected)
    }

    fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("place_call"))
    }

    fn answer(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("answer"))
    }

    fn reject(&mut self) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("reject"))
    }

    fn hangup(&mut self) -> Result<(), ProviderError> {
        Ok(())
    }

    fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
        Ok(())
    }

    fn send_meeting_chat(&mut self, text: &str) -> Result<(), ProviderError> {
        self.meeting_chat.lock().unwrap().push(text.to_string());
        Ok(())
    }
}

/// As [`in_call`], but a connected Jitsi meeting whose **Provider** reports `people` as
/// **Call** tiles (`(endpoint, name)`), with its **MeetingChat**.
pub(crate) fn jitsi_meeting(
    transcriber: impl Transcriber + 'static,
    people: &[(&str, &str)],
) -> InCall {
    let account_id = jitsi_hub_account_id();
    let (mut hub, tap, remote, models) = transcribing_hub(work_config(&work()), transcriber);
    let meeting_chat = Arc::new(Mutex::new(Vec::new()));
    hub.attach_call_provider(Box::new(JitsiMeeting {
        account_id: account_id.clone(),
        meeting_chat: Arc::clone(&meeting_chat),
    }));
    hub.apply_call_event(
        account_id.clone(),
        xbabel_core::CallEvent::State(CallState::Connected),
    );
    let mut call = InCall {
        hub,
        tap,
        remote,
        account_id,
        meeting_chat,
        _models: models,
    };
    report_tiles(&mut call, people);
    call
}

/// The Jitsi **Provider** reports these **Participant**s as tiles, in this order.
pub(crate) fn report_tiles(call: &mut InCall, people: &[(&str, &str)]) {
    let tiles = people
        .iter()
        .map(|(id, name)| CallTile {
            participant: Participant {
                id: (*id).into(),
                display_name: (*name).into(),
                email: None,
            },
        })
        .collect();
    call.hub.apply_call_event(
        call.account_id.clone(),
        xbabel_core::CallEvent::Media(xbabel_core::CallMediaSurface {
            tiles,
            shared_screen: None,
        }),
    );
}

/// `endpoint` writes `text` into the **MeetingChat** of the Jitsi **Call**.
pub(crate) fn meeting_writes(call: &mut InCall, endpoint: &str, text: &str) {
    let mut line = ChatLine::plain(format!("jitsi-chat-{endpoint}-{text}"), text);
    line.sender_id = Some(endpoint.into());
    call.hub.apply_call_event(
        call.account_id.clone(),
        xbabel_core::CallEvent::MeetingChat(line),
    );
}
