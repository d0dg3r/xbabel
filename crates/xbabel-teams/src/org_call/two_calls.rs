//! A live **Call** and one on **Hold** aside, and making one of them.

use super::engine_port::{GroupChat, OrgCallEnginePort};
use super::organizer_limits::OrganizerLimits;
use super::*;
use std::time::Duration;
use tokio::time::Instant;

/// Teams answers a merge with a callback. Without one both **Call**s go on.
const MERGE_ANSWER_TIMEOUT: Duration = Duration::from_secs(30);

/// One **Call** of the engine, with what the **Hub** needs to hear again when it comes back.
pub(super) struct OneCall {
    pub(super) handle: calling::CallHandle,
    pub(super) in_meeting: bool,
    /// The room has its own microphone and speaker.
    room_sound: bool,
    own_mri: String,
    limits: OrganizerLimits,
    replacement: Option<calling::Replacement>,
    last_events: Vec<CallEvent>,
}

impl OneCall {
    pub(super) fn new(handle: calling::CallHandle, in_meeting: bool, own_mri: &str) -> Self {
        Self {
            handle,
            in_meeting,
            room_sound: false,
            own_mri: own_mri.to_owned(),
            limits: OrganizerLimits::default(),
            replacement: None,
            last_events: Vec::new(),
        }
    }

    pub(super) fn send(&self, command: calling::CallCommand) {
        let _ = self.handle.commands.send(command);
    }

    /// Leave sound and microphone to the room, or take the sound back. The microphone stays
    /// muted then: only the user opens it.
    pub(super) fn set_room_sound(&mut self, room: bool) {
        self.room_sound = room;
        if room {
            self.send(calling::CallCommand::Mute(calling::MuteCommand::Mute));
        }
        let percent = if room { 0 } else { 100 };
        self.send(calling::CallCommand::SetSpeakerVolume(percent));
    }

    /// Whether `command` would make this computer heard or let it play in a room with its own
    /// sound.
    pub(super) fn leaves_to_room(&self, command: &CallCommand) -> bool {
        self.room_sound
            && matches!(
                command,
                CallCommand::SetMuted(false)
                    | CallCommand::ToggleMute
                    | CallCommand::SetSpeakerVolume(_)
            )
    }

    /// Where Teams takes the person of this **Call** over from.
    pub(super) fn replacement(&self) -> Option<calling::Replacement> {
        self.replacement.clone()
    }

    /// Keep what `update` says about the **Call**; answers what the **Hub** has to hear of it.
    pub(super) fn note(&mut self, update: &calling::CallUpdate) -> Vec<CallEvent> {
        if let calling::CallUpdate::ReplacementLink(replacement) = update {
            self.replacement = Some(replacement.clone());
        }
        let limits = self.limits.hear(update, &self.own_mri);
        let company = match update {
            calling::CallUpdate::Roster(roster) if self.in_meeting => {
                let others = super::roster_tiles::has_others(roster, &self.own_mri);
                Some(CallEvent::OthersInMeeting(others))
            }
            _ => None,
        };
        let events: Vec<CallEvent> = limits.into_iter().chain(company).collect();
        for event in &events {
            self.remember(event);
        }
        events
    }

    /// Keep the newest event of each kind that describes the **Call**.
    pub(super) fn remember(&mut self, event: &CallEvent) {
        if !matches!(
            event,
            CallEvent::Hold(_)
                | CallEvent::Media(_)
                | CallEvent::Muted(_)
                | CallEvent::Camera(_)
                | CallEvent::TurnedOffForMe(_)
                | CallEvent::OthersInMeeting(_)
        ) {
            return;
        }
        let kind = std::mem::discriminant(event);
        self.last_events
            .retain(|known| std::mem::discriminant(known) != kind);
        self.last_events.push(event.clone());
    }

    pub(super) fn said(&self) -> Vec<CallEvent> {
        self.last_events.clone()
    }

    /// Take an update while this **Call** is aside. Returns whether the **Call** ended.
    pub(super) fn keep_aside(&mut self, update: calling::CallUpdate) -> bool {
        if matches!(update, calling::CallUpdate::VideoReady) {
            // Nobody draws it. Pictures left in the slot would only be old.
            drop(self.handle.video.drain());
            return false;
        }
        // The events are remembered until the **Call** comes back.
        let _ = self.note(&update);
        let mut ended = false;
        for event in map_call_update(update) {
            ended |= event == CallEvent::State(CallState::Ended);
            self.remember(&event);
        }
        ended
    }
}

/// The next update of `call`; waits for ever without one.
pub(super) async fn next_update(call: &mut Option<OneCall>) -> Option<calling::CallUpdate> {
    match call.as_mut() {
        Some(call) => call.handle.updates.recv().await,
        None => std::future::pending().await,
    }
}

/// A merge on its way.
#[derive(Default)]
pub(super) struct Merge {
    /// The person to take over, until the engine has the command.
    person: Option<(calling::Callee, calling::Replacement)>,
    group: Option<GroupChat>,
    conversation_id: Option<String>,
    give_up_at: Option<Instant>,
}

/// What a merge waited for.
pub(super) enum MergeStep {
    Group(Option<String>),
    NoAnswer,
}

impl Merge {
    /// Two 1:1 **Call**s get a group chat of everybody first, as in Teams.
    pub(super) fn start<E: OrgCallEnginePort>(
        engine: &E,
        held: &Participant,
        live: Option<&Participant>,
        replaces: calling::Replacement,
    ) -> Self {
        let callee = calling::Callee {
            mri: org_callee_mri(&held.id),
            display_name: held.display_name.clone(),
        };
        let group: GroupChat = match live {
            Some(live) => {
                let created = engine.create_group(vec![live.id.clone(), held.id.clone()]);
                Box::pin(created)
            }
            None => Box::pin(async { Some(String::new()) }),
        };
        Self {
            person: Some((callee, replaces)),
            group: Some(group),
            conversation_id: None,
            give_up_at: Some(Instant::now() + MERGE_ANSWER_TIMEOUT),
        }
    }

    pub(super) async fn next_step(&mut self) -> MergeStep {
        let Some(give_up_at) = self.give_up_at else {
            return std::future::pending().await;
        };
        let group = async {
            match self.group.as_mut() {
                Some(group) => group.await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            created = group => MergeStep::Group(created),
            () = tokio::time::sleep_until(give_up_at) => MergeStep::NoAnswer,
        }
    }

    /// Tell the live **Call** to take the person over, or say that the merge failed.
    pub(super) fn go_on(&mut self, step: MergeStep, live: Option<&OneCall>) -> Option<CallEvent> {
        self.group = None;
        let (MergeStep::Group(Some(thread)), Some(live), Some((callee, replaces))) =
            (step, live, self.person.take())
        else {
            *self = Self::default();
            return Some(CallEvent::MergeFailed);
        };
        self.conversation_id = Some(thread).filter(|thread| !thread.is_empty());
        live.send(calling::CallCommand::Merge {
            callee,
            replaces,
            group_thread: self.conversation_id.clone(),
        });
        None
    }

    /// What Teams answered. `None`: nobody waits for it any more.
    pub(super) fn answered(&mut self, succeeded: bool) -> Option<CallEvent> {
        self.give_up_at?;
        let merge = std::mem::take(self);
        Some(if succeeded {
            CallEvent::HeldCallMerged {
                conversation_id: merge.conversation_id,
            }
        } else {
            CallEvent::MergeFailed
        })
    }
}
