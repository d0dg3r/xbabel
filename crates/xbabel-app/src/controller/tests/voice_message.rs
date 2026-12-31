//! teams-engine-upstream-wave-3 11: the **Hub** records, discards, sends and plays voice
//! messages. A stand-in computer; no microphone and no speaker is opened.

use super::*;
use crate::controller::chats::PendingMark;
use crate::controller::voice_message::{
    VOICE_DRAFT, VoiceButton, VoiceComposer, VoiceComputer, VoicePlayback, VoiceTake,
};
use crate::ui_settings::connect_form_tests::shell;
use gpui::{TestAppContext, VisualTestContext};
use gpui_kit::Modifiers;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;
use xbabel_core::{
    ChatAction, ChatActionOutcome, ChatActionTicket, DeviceChoice, FinishedChatAction,
    MessageActionSupport, MessagePart, VoiceClip,
};

const ADA: &str = "19:ada@unq.gbl.spaces";
const GRACE: &str = "19:grace@unq.gbl.spaces";
const RECORDING: &str = "https://de-api.asm.skype.com/v1/objects/0-a/views/audio";

type Fetched = (String, Result<Vec<u8>, String>);
type Played = (Vec<u8>, Duration, DeviceChoice);

/// What the test sees and sets of the computer and of the **Provider**.
#[derive(Default)]
pub(super) struct World {
    /// How many microphones are open.
    open: Cell<u32>,
    microphones: RefCell<Vec<DeviceChoice>>,
    seconds: Cell<u32>,
    /// The recording ended by itself.
    ended: Cell<bool>,
    /// The file of the recording is still being written.
    slow: Cell<bool>,
    broken: Cell<bool>,
    played: RefCell<Vec<Played>>,
    playing: Cell<bool>,
    paused: Cell<bool>,
    position: Cell<Duration>,
    playback_ended: Cell<bool>,
    unplayable: Cell<bool>,
    actions: RefCell<Vec<(ChatActionTicket, ChatAction)>>,
    finished: RefCell<Vec<FinishedChatAction>>,
    fetches: RefCell<Vec<String>>,
    fetched: RefCell<Vec<Fetched>>,
    loading: RefCell<Option<String>>,
}

impl World {
    pub(super) fn sent(&self) -> Vec<(String, u32)> {
        let actions = self.actions.borrow();
        actions
            .iter()
            .filter_map(|(_, action)| match action {
                ChatAction::SendVoice {
                    conversation_id,
                    clip,
                } => Some((conversation_id.clone(), clip.seconds)),
                _ => None,
            })
            .collect()
    }

    fn answer(&self, result: Result<ChatActionOutcome, ProviderError>) {
        let ticket = self.actions.borrow().last().expect("a started send").0;
        let finished = FinishedChatAction { ticket, result };
        self.finished.borrow_mut().push(finished);
    }
}

struct Desk(Rc<World>);

struct Take(Rc<World>, bool);

struct Tape(Rc<World>);

impl VoiceComputer for Desk {
    fn record(&mut self, microphone: DeviceChoice) -> Box<dyn VoiceTake> {
        self.0.open.set(self.0.open.get() + 1);
        self.0.microphones.borrow_mut().push(microphone);
        Box::new(Take(Rc::clone(&self.0), false))
    }

    fn play(
        &mut self,
        recording: std::sync::Arc<[u8]>,
        from: Duration,
        speaker: DeviceChoice,
    ) -> Box<dyn VoicePlayback> {
        let played = (recording.to_vec(), from, speaker);
        self.0.played.borrow_mut().push(played);
        self.0.playing.set(true);
        self.0.paused.set(false);
        self.0.playback_ended.set(false);
        self.0.position.set(from);
        Box::new(Tape(Rc::clone(&self.0)))
    }
}

impl VoiceTake for Take {
    fn elapsed(&self) -> Duration {
        Duration::from_secs(self.0.seconds.get().into())
    }

    fn level(&self) -> f32 {
        0.5
    }

    fn ended(&self) -> bool {
        self.0.ended.get()
    }

    fn stop(&mut self) {
        self.1 = true;
    }

    fn clip(&mut self) -> Option<Result<VoiceClip, String>> {
        assert!(self.1, "asked for the file of a running recording");
        if self.0.slow.get() {
            return None;
        }
        Some(match self.0.broken.get() {
            true => Err("the microphone gives no sound".into()),
            false => Ok(VoiceClip::new(b"clip".to_vec(), self.0.seconds.get())),
        })
    }
}

impl Drop for Take {
    fn drop(&mut self) {
        self.0.open.set(self.0.open.get() - 1);
    }
}

impl VoicePlayback for Tape {
    fn set_paused(&self, paused: bool) {
        self.0.paused.set(paused);
    }

    fn paused(&self) -> bool {
        self.0.paused.get()
    }

    fn seek(&self, to: Duration) {
        self.0.position.set(to);
    }

    fn position(&self) -> Duration {
        self.0.position.get()
    }

    fn length(&self) -> Option<Duration> {
        Some(Duration::from_secs(20))
    }

    fn ended(&self) -> bool {
        self.0.playback_ended.get()
    }

    fn failed(&self) -> bool {
        self.0.unplayable.get()
    }
}

impl Drop for Tape {
    fn drop(&mut self) {
        self.0.playing.set(false);
    }
}

struct VoiceChat {
    account_id: AccountId,
    offers: bool,
    world: Rc<World>,
}

impl ChatProvider for VoiceChat {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }
    fn session_health(&self) -> SessionHealth {
        SessionHealth::Connected
    }
    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        let row = |id: &str, title: &str| {
            let (context, kind) = (ContextKind::Work, ConversationKind::Direct);
            archive_summary("teams-org", context, id, title, kind)
        };
        Ok(vec![row(ADA, "Ada Lovelace"), row(GRACE, "Grace Hopper")])
    }
    fn latest_messages(&self, id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        let mut line = ChatLine::plain("m1", "");
        line.parts = vec![MessagePart::Voice {
            url: RECORDING.into(),
            seconds: 20,
        }];
        Ok(if id == ADA { vec![line] } else { Vec::new() })
    }
    fn begin_background_latest_messages(&self, id: &str) -> bool {
        *self.world.loading.borrow_mut() = Some(id.into());
        true
    }
    fn take_background_latest_messages(
        &self,
    ) -> Option<(String, Result<Vec<ChatLine>, ProviderError>)> {
        let id = self.world.loading.borrow_mut().take()?;
        let lines = self.latest_messages(&id);
        Some((id, lines))
    }
    fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
        panic!("nothing blocks the caller")
    }
    fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }
    fn message_action_support(&self) -> MessageActionSupport {
        MessageActionSupport {
            voice_message: self.offers,
            ..MessageActionSupport::ALL
        }
    }
    fn begin_chat_action(&mut self, action: ChatAction) -> Option<ChatActionTicket> {
        let ticket = ChatActionTicket::next();
        self.world.actions.borrow_mut().push((ticket, action));
        Some(ticket)
    }
    fn take_finished_chat_actions(&mut self) -> Vec<FinishedChatAction> {
        std::mem::take(&mut *self.world.finished.borrow_mut())
    }
    fn begin_media_fetch(&self, url: &str) -> bool {
        self.world.fetches.borrow_mut().push(url.into());
        true
    }
    fn take_fetched_media(&self) -> Vec<Fetched> {
        std::mem::take(&mut *self.world.fetched.borrow_mut())
    }
}

/// The **Hub** with Ada's **Conversation** open on a **Provider** that `offers` voice messages.
pub(super) fn hub(offers: bool) -> (HubController, Rc<World>) {
    let world = Rc::new(World::default());
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(dual_teams_hub_config(), Box::new(store)).expect("boot");
    let account_id = AccountId("teams-org".into());
    hub.note_live_session(account_id.clone(), 9222);
    hub.attach_chat_provider(Box::new(VoiceChat {
        account_id,
        offers,
        world: Rc::clone(&world),
    }));
    hub.install_voice_computer(Box::new(Desk(Rc::clone(&world))));
    hub.set_section(HubSection::Chats);
    hub.refresh_live_inbox();
    hub.open_conversation(ADA).expect("open");
    hub.poll_open_history();
    (hub, world)
}

fn record(hub: &mut HubController, world: &World, seconds: u32) {
    world.seconds.set(seconds);
    hub.start_voice_recording();
    hub.poll_voice_messages();
}

fn pending(hub: &HubController) -> Vec<(Vec<MessagePart>, Option<PendingMark>)> {
    let messages = hub.prepared_stream().expect("open stream").messages;
    messages
        .into_iter()
        .filter(|message| message.pending.is_some())
        .map(|message| (message.parts, message.pending))
        .collect()
}

#[test]
fn a_recording_shows_its_time_and_level_and_sends_nothing_by_itself() {
    let (mut hub, world) = hub(true);
    assert!(hub.offers_voice_message());
    assert_eq!(hub.voice_composer(), None);

    record(&mut hub, &world, 65);

    let levels = vec![0.5];
    let time = "1:05".to_owned();
    assert_eq!(
        hub.voice_composer(),
        Some(VoiceComposer::Recording { time, levels })
    );
    assert!(hub.voice_messages_move());
    assert_eq!(world.open.get(), 1);
    assert_eq!(*world.microphones.borrow(), [DeviceChoice::SystemDefault]);

    // The longest time is over: the microphone closes, and the clip waits for a click.
    world.ended.set(true);
    hub.poll_voice_messages();
    let ready = VoiceComposer::Ready { seconds: 65 };
    assert_eq!(hub.voice_composer(), Some(ready));
    assert_eq!(world.open.get(), 0);
    assert!(!hub.voice_messages_move());
    assert!(world.sent().is_empty());
}

#[test]
fn a_recording_uses_the_microphone_and_a_player_the_speaker_of_the_settings() {
    let (mut hub, world) = hub(true);
    let device = |key: &str| DeviceChoice::Device(key.into());
    hub.set_hub_call_device(HubCallDeviceRole::Microphone, device("mic-usb"))
        .unwrap();
    hub.set_hub_call_device(HubCallDeviceRole::Speaker, device("spk-usb"))
        .unwrap();
    record(&mut hub, &world, 3);
    hub.stop_voice_recording();
    hub.toggle_voice_playback(VOICE_DRAFT);
    assert_eq!(*world.microphones.borrow(), [device("mic-usb")]);
    let played = (b"clip".to_vec(), Duration::ZERO, device("spk-usb"));
    assert_eq!(*world.played.borrow(), [played]);
}

#[test]
fn a_discarded_recording_is_gone_and_the_microphone_closes() {
    let (mut hub, world) = hub(true);
    record(&mut hub, &world, 3);
    hub.discard_voice_recording();
    assert_eq!((hub.voice_composer(), world.open.get()), (None, 0));

    record(&mut hub, &world, 3);
    hub.stop_voice_recording();
    hub.discard_voice_recording();
    hub.poll_voice_messages();
    assert_eq!(hub.voice_composer(), None);
    hub.send_voice_message();
    assert!(world.sent().is_empty() && pending(&hub).is_empty());
}

#[test]
fn send_goes_out_from_the_running_recording_and_after_listening() {
    for listen_first in [false, true] {
        let (mut hub, world) = hub(true);
        record(&mut hub, &world, 7);
        if listen_first {
            hub.stop_voice_recording();
        }
        hub.send_voice_message();
        hub.send_voice_message();

        assert_eq!(hub.voice_composer(), None);
        assert_eq!(world.open.get(), 0);
        assert_eq!(world.sent(), [(ADA.to_owned(), 7)]);
        let shown = pending(&hub);
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].1, Some(PendingMark::Sending));
        assert!(matches!(
            shown[0].0[..],
            [MessagePart::Voice { seconds: 7, .. }]
        ));
    }
}

#[test]
fn a_refused_voice_message_stays_with_its_sound_and_can_be_sent_again() {
    let (mut hub, world) = hub(true);
    record(&mut hub, &world, 7);
    hub.send_voice_message();
    world.answer(Err(ProviderError::new("offline")));
    hub.poll_chat_actions();

    let shown = pending(&hub);
    assert_eq!(shown[0].1, Some(PendingMark::NotSent));
    let [MessagePart::Voice { url, .. }] = &shown[0].0[..] else {
        panic!("no recording: {shown:?}");
    };
    hub.toggle_voice_playback(url);
    assert_eq!(world.played.borrow()[0].0, b"clip");
    assert!(world.fetches.borrow().is_empty(), "it lies on this side");

    let line = hub.open_thread().unwrap().lines.last().unwrap().id.clone();
    hub.retry_pending_message(&line);
    assert_eq!(world.sent().len(), 2);
    let message_id = "1700000005000".to_owned();
    world.answer(Ok(ChatActionOutcome::Sent { message_id }));
    hub.poll_chat_actions();
    assert!(pending(&hub).is_empty());
    let sent = hub.open_thread().unwrap().lines.last().unwrap().id.clone();
    assert_eq!(sent, "1700000005000");
}

#[test]
fn the_live_copy_of_a_voice_message_takes_its_place_and_never_that_of_a_text() {
    let (mut hub, world) = hub(true);
    record(&mut hub, &world, 7);
    hub.send_voice_message();
    let account = AccountId("teams-org".into());
    let mut copy = ChatLine::plain("1700000005000", "").with_from_self(true);
    copy.parts = vec![MessagePart::File {
        name: "plan.pdf".into(),
        url: "https://example.com/plan.pdf".into(),
    }];
    hub.deliver_chat_line(&account, ADA, copy.clone());
    assert_eq!(pending(&hub).len(), 1, "a file is not the voice message");

    copy.id = "1700000006000".into();
    copy.parts = vec![MessagePart::Voice {
        url: RECORDING.into(),
        seconds: 7,
    }];
    hub.deliver_chat_line(&account, ADA, copy);
    assert!(pending(&hub).is_empty());
}

#[test]
fn leaving_the_conversation_closes_the_microphone_and_keeps_nothing() {
    let elsewhere: [fn(&mut HubController); 2] = [
        |hub| hub.open_conversation(GRACE).expect("open"),
        |hub| hub.set_section(HubSection::Calendar),
    ];
    for leave in elsewhere {
        let (mut hub, world) = hub(true);
        record(&mut hub, &world, 3);
        leave(&mut hub);
        assert_eq!(hub.voice_composer(), None);
        hub.poll_voice_messages();
        assert_eq!(world.open.get(), 0);
        hub.set_section(HubSection::Chats);
        hub.open_conversation(ADA).expect("open");
        assert_eq!(hub.voice_composer(), None);
        assert!(world.sent().is_empty());
    }
}

#[test]
fn a_sent_recording_still_goes_to_its_conversation_when_another_one_opens() {
    let (mut hub, world) = hub(true);
    record(&mut hub, &world, 3);
    world.slow.set(true);
    hub.send_voice_message();
    assert_eq!(hub.voice_composer(), Some(VoiceComposer::Finishing));
    hub.open_conversation(GRACE).expect("open");
    hub.poll_voice_messages();
    world.slow.set(false);
    hub.poll_voice_messages();
    assert_eq!(world.sent(), [(ADA.to_owned(), 3)]);
}

#[test]
fn a_microphone_without_sound_says_so_and_keeps_nothing() {
    let (mut hub, world) = hub(true);
    record(&mut hub, &world, 0);
    world.broken.set(true);
    world.ended.set(true);
    hub.poll_voice_messages();
    assert_eq!(hub.voice_composer(), None);
    let german = hub.voice_notice().expect("a sentence").text;
    assert!(german.contains("Mikrofon"), "{german}");
    hub.set_interface_language(InterfaceLanguage::English)
        .unwrap();
    let english = hub.voice_notice().expect("a sentence").text;
    assert!(english.contains("microphone"), "{english}");

    world.broken.set(false);
    world.ended.set(false);
    record(&mut hub, &world, 1);
    assert_eq!(hub.voice_notice(), None);
}

#[test]
fn a_voice_message_is_offered_only_where_it_can_be_sent() {
    let (hub_without, _) = hub(false);
    assert!(!hub_without.offers_voice_message());

    let (mut replying, world) = hub(true);
    replying
        .run_open_message_action("m1", MessageActionKind::Reply)
        .expect("reply");
    assert!(!replying.offers_voice_message());
    replying.start_voice_recording();
    assert_eq!(world.open.get(), 0);

    let (mut elsewhere, _) = hub(true);
    elsewhere.set_section(HubSection::Channels);
    assert!(!elsewhere.offers_voice_message());
}

#[test]
fn a_received_recording_loads_on_a_click_then_plays_pauses_and_seeks() {
    let (mut hub, world) = hub(true);
    hub.request_open_thread_media();
    assert!(world.fetches.borrow().is_empty(), "nothing loads unasked");
    let idle = hub.voice_player(RECORDING, 20);
    assert_eq!((idle.button, &*idle.time_left), (VoiceButton::Play, "0:20"));

    hub.toggle_voice_playback(RECORDING);
    assert_eq!(*world.fetches.borrow(), [RECORDING]);
    assert!(hub.voice_player(RECORDING, 20).loading);
    let loaded = (RECORDING.to_owned(), Ok(b"theirs".to_vec()));
    world.fetched.borrow_mut().push(loaded);
    assert!(hub.take_loaded_chat_media().is_empty(), "not a picture");
    assert_eq!(world.played.borrow()[0].0, b"theirs");

    world.position.set(Duration::from_secs(5));
    let playing = hub.voice_player(RECORDING, 20);
    assert_eq!(playing.button, VoiceButton::Pause);
    assert_eq!((playing.share, &*playing.time_left), (0.25, "0:15"));
    hub.toggle_voice_playback(RECORDING);
    assert!(world.paused.get());
    assert_eq!(hub.voice_player(RECORDING, 20).button, VoiceButton::Play);
    hub.seek_voice_playback(RECORDING, 20, 0.5);
    assert_eq!(world.position.get(), Duration::from_secs(10));
    hub.toggle_voice_playback(RECORDING);
    assert!(!world.paused.get());

    world.playback_ended.set(true);
    hub.poll_voice_messages();
    let over = hub.voice_player(RECORDING, 20);
    assert_eq!((over.button, over.share), (VoiceButton::Play, 0.));
    hub.toggle_voice_playback(RECORDING);
    assert_eq!(world.fetches.borrow().len(), 1, "the file is still here");
    assert_eq!(world.played.borrow().len(), 2);
}

#[test]
fn a_recording_that_does_not_load_or_play_says_so_and_offers_another_try() {
    let (mut hub, world) = hub(true);
    hub.toggle_voice_playback(RECORDING);
    let lost = (RECORDING.to_owned(), Err("404".to_owned()));
    world.fetched.borrow_mut().push(lost);
    hub.take_loaded_chat_media();
    let failed = hub.voice_player(RECORDING, 20);
    assert_eq!(failed.button, VoiceButton::Retry);
    assert!(failed.failure.is_some());

    hub.toggle_voice_playback(RECORDING);
    let loaded = (RECORDING.to_owned(), Ok(b"noise".to_vec()));
    world.fetched.borrow_mut().push(loaded);
    hub.take_loaded_chat_media();
    world.unplayable.set(true);
    hub.poll_voice_messages();
    assert_eq!(hub.voice_player(RECORDING, 20).button, VoiceButton::Retry);
}

#[test]
fn a_player_stops_when_a_recording_starts_or_the_conversation_is_left() {
    let stops: [fn(&mut HubController); 2] = [
        |hub| hub.start_voice_recording(),
        |hub| hub.open_conversation(GRACE).expect("open"),
    ];
    for stop in stops {
        let (mut hub, world) = hub(true);
        hub.toggle_voice_playback(RECORDING);
        let loaded = (RECORDING.to_owned(), Ok(b"theirs".to_vec()));
        world.fetched.borrow_mut().push(loaded);
        hub.take_loaded_chat_media();
        assert!(world.playing.get());
        stop(&mut hub);
        hub.poll_voice_messages();
        assert!(!world.playing.get());
    }
}

fn click(window: &mut VisualTestContext, selector: &'static str) {
    let bounds = window
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("«{selector}» is not drawn"));
    window.simulate_click(bounds.center(), Modifiers::default());
    window.run_until_parked();
}

#[test]
fn the_shell_records_listens_and_sends_with_its_buttons() {
    let mut app = TestAppContext::single();
    let (hub, world) = hub(true);
    world.seconds.set(4);
    let (_view, window) = shell(&mut app, hub);
    click(window, "chat-record-voice");
    assert_eq!(world.open.get(), 1);
    assert!(window.debug_bounds("voice-recording").is_some());
    assert!(window.debug_bounds("chat-record-voice").is_none());
    click(window, "voice-stop");
    assert_eq!(world.open.get(), 0);
    click(window, "voice-again");
    assert_eq!(world.open.get(), 1);
    click(window, "voice-discard");
    assert!(world.sent().is_empty());
    assert!(window.debug_bounds("voice-recording").is_none());

    click(window, "chat-record-voice");
    click(window, "voice-send");
    assert_eq!(world.sent(), [(ADA.to_owned(), 4)]);
    assert!(window.debug_bounds("chat-record-voice").is_some());
}

#[test]
fn the_shell_plays_a_recording_of_the_stream_and_seeks_on_its_track() {
    let mut app = TestAppContext::single();
    let (hub, world) = hub(true);
    let (view, window) = shell(&mut app, hub);
    click(window, "voice-play");
    assert_eq!(*world.fetches.borrow(), [RECORDING]);
    let loaded = (RECORDING.to_owned(), Ok(b"theirs".to_vec()));
    world.fetched.borrow_mut().push(loaded);
    view.update(window, |view, cx| view.hub_tick(1, cx));
    assert!(world.playing.get());
    click(window, "voice-track");
    assert_eq!(world.position.get(), Duration::from_secs(10));
    click(window, "voice-play");
    assert!(world.paused.get());
}
