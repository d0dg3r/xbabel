//! Plays one voice message at a time: a received one after its click loaded it, an own one
//! from this side.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use super::{HubController, OWN_CLIP_PREFIX, Row, VoicePlayback, clock};

/// The address of the recording that waits in the composer.
pub(crate) const VOICE_DRAFT: &str = "own-voice:draft";

/// What the click on the round button of a player does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoiceButton {
    Play,
    Pause,
    Retry,
}

/// One player as the stream or the composer paints it.
#[derive(Debug, Clone, PartialEq)]
pub struct VoicePlayerView {
    pub button: VoiceButton,
    /// The name of the button for a pointer that rests on it.
    pub label: &'static str,
    pub loading: bool,
    /// The sentence in place of the track.
    pub failure: Option<&'static str>,
    /// How much was played, from 0 to 1.
    pub share: f32,
    pub time_left: String,
}

enum Step {
    Loading,
    Playing(Box<dyn VoicePlayback>),
    Failed,
}

#[derive(Default)]
pub(super) struct Player {
    row: Option<Row>,
    active: Option<(String, Step)>,
    /// Where a recording that does not play goes on.
    places: HashMap<String, Duration>,
    /// The last file a **Provider** gave.
    loaded: Option<(String, Arc<[u8]>)>,
    /// Files asked for: they are no pictures, also when nobody waits any more.
    asked: Vec<String>,
}

impl Player {
    fn step(&self, url: &str) -> Option<&Step> {
        let (active, step) = self.active.as_ref()?;
        (active == url).then_some(step)
    }

    fn playback(&self, url: &str) -> Option<&dyn VoicePlayback> {
        match self.step(url)? {
            Step::Playing(playback) => Some(playback.as_ref()),
            _ => None,
        }
    }

    /// Stops; the place is kept.
    fn stop(&mut self) {
        if let Some((url, Step::Playing(playback))) = self.active.take()
            && !playback.ended()
        {
            self.places.insert(url, playback.position());
        }
    }

    pub(super) fn forget(&mut self, url: &str) {
        if self.step(url).is_some() {
            self.active = None;
        }
        self.places.remove(url);
    }

    pub(super) fn leave_row(&mut self, row: Option<&Row>) {
        if self.row.as_ref() != row {
            self.row = row.cloned();
            self.active = None;
            self.places.clear();
            self.loaded = None;
        }
    }

    pub(super) fn moves(&self) -> bool {
        match &self.active {
            Some((_, Step::Loading)) => true,
            Some((_, Step::Playing(playback))) => !playback.paused() || playback.length().is_none(),
            _ => false,
        }
    }

    pub(super) fn poll(&mut self) {
        let Some((url, step)) = &mut self.active else {
            return;
        };
        if let Step::Playing(playback) = step {
            if playback.failed() {
                *step = Step::Failed;
            } else if playback.ended() {
                self.places.remove(url);
                self.active = None;
            }
        }
    }
}

impl HubController {
    pub(super) fn stop_voice_player(&mut self) {
        self.voice_messages.player.stop();
    }

    /// The player of the recording at `url`; `seconds` is its length as its message names it.
    pub fn voice_player(&self, url: &str, seconds: u32) -> VoicePlayerView {
        let player = &self.voice_messages.player;
        let playback = player.playback(url);
        let named = Duration::from_secs(seconds.into());
        let length = playback
            .and_then(|playback| playback.length())
            .unwrap_or(named);
        let place = match playback {
            Some(playback) => playback.position(),
            None => player.places.get(url).copied().unwrap_or_default(),
        }
        .min(length);
        let button = match player.step(url) {
            Some(Step::Failed) => VoiceButton::Retry,
            Some(Step::Playing(playback)) if !playback.paused() => VoiceButton::Pause,
            _ => VoiceButton::Play,
        };
        let share = if length.is_zero() {
            0.
        } else {
            place.as_secs_f32() / length.as_secs_f32()
        };
        VoicePlayerView {
            button,
            label: self.voice_button_label(button),
            loading: matches!(player.step(url), Some(Step::Loading))
                || playback.is_some_and(|playback| playback.length().is_none()),
            failure: (button == VoiceButton::Retry).then(|| self.voice_not_playable_text()),
            share,
            time_left: clock(length - Duration::from_secs(place.as_secs())),
        }
    }

    /// The round button: plays, pauses, goes on, or tries again. While a recording runs it
    /// does nothing: the microphone would hear it.
    pub fn toggle_voice_playback(&mut self, url: &str) {
        if self.voice_records() {
            return;
        }
        let row = self.voice_row();
        let player = &mut self.voice_messages.player;
        player.leave_row(row.as_ref());
        match player.step(url) {
            Some(Step::Loading) => return,
            Some(Step::Playing(playback)) if !playback.ended() => {
                playback.set_paused(!playback.paused());
                return;
            }
            _ => player.stop(),
        }
        let loaded = player.loaded.as_ref().filter(|(kept, _)| kept == url);
        let bytes = loaded.map(|(_, bytes)| Arc::clone(bytes));
        match bytes.or_else(|| self.own_clip(url)) {
            Some(bytes) => self.play_voice(url, bytes),
            None => self.load_voice(url),
        }
    }

    fn play_voice(&mut self, url: &str, bytes: Arc<[u8]>) {
        let speaker = self.hub_call_devices().speaker;
        let voice = &mut self.voice_messages;
        let from = voice.player.places.remove(url).unwrap_or_default();
        let step = match &mut voice.computer {
            Some(computer) => Step::Playing(computer.play(bytes, from, speaker)),
            None => Step::Failed,
        };
        voice.player.active = Some((url.to_owned(), step));
    }

    fn load_voice(&mut self, url: &str) {
        let account_id = self.voice_row().map(|(account_id, _)| account_id);
        let provider = (self.chat_providers.iter())
            .find(|provider| Some(provider.account_id()) == account_id.as_ref())
            .filter(|_| !url.starts_with(OWN_CLIP_PREFIX));
        let asked = &mut self.voice_messages.player.asked;
        let on_its_way = asked.iter().any(|kept| kept == url);
        let started =
            on_its_way || provider.is_some_and(|provider| provider.begin_media_fetch(url));
        if started && !on_its_way {
            asked.push(url.to_owned());
        }
        let step = if started { Step::Loading } else { Step::Failed };
        self.voice_messages.player.active = Some((url.to_owned(), step));
    }

    /// A finished download. `false` when it is no recording.
    pub(in crate::controller) fn take_loaded_voice(
        &mut self,
        url: &str,
        file: &Result<Vec<u8>, String>,
    ) -> bool {
        let player = &mut self.voice_messages.player;
        let Some(at) = player.asked.iter().position(|asked| asked == url) else {
            return false;
        };
        player.asked.swap_remove(at);
        let waits = matches!(player.step(url), Some(Step::Loading));
        self.forget_chat_media(&[url.to_owned()]);
        match file {
            _ if !waits => {}
            Ok(bytes) => {
                let bytes: Arc<[u8]> = bytes.as_slice().into();
                self.voice_messages.player.loaded = Some((url.to_owned(), Arc::clone(&bytes)));
                self.play_voice(url, bytes);
            }
            Err(_) => self.voice_messages.player.active = Some((url.to_owned(), Step::Failed)),
        }
        true
    }

    /// A click or a drag on the track. It also moves a recording that does not play yet.
    pub fn seek_voice_playback(&mut self, url: &str, seconds: u32, share: f32) {
        let share = share.clamp(0., 1.);
        let player = &mut self.voice_messages.player;
        match player.playback(url) {
            Some(playback) => {
                if let Some(length) = playback.length() {
                    playback.seek(length.mul_f32(share));
                }
            }
            None => {
                let place = Duration::from_secs(seconds.into()).mul_f32(share);
                player.places.insert(url.to_owned(), place);
            }
        }
    }
}
