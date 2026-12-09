//! The meeting's **Participant**s from MUC presence, as the cockpit shows them.

use xbabel_core::{
    CallMediaSurface, CallParticipantMarks, CallParticipantState, CallTile, Participant,
};

use crate::xml::Elem;

/// The MUC resource Jicofo joins the room with.
const FOCUS: &str = "focus";

#[derive(Debug, Clone)]
struct Member {
    endpoint: String,
    nick: String,
    muted: bool,
    camera: bool,
    /// `jitsi_participant_raisedHand` is in the presence.
    hand: bool,
}

/// The other **Participant**s in the room, in the order they joined. Our own occupant and the
/// focus are not **Participant**s.
#[derive(Debug, Default)]
pub struct Roster {
    room_jid: String,
    own: String,
    members: Vec<Member>,
    dominant: Option<String>,
    /// Endpoints whose hand went up since the last `take_raised_hands`.
    raised: Vec<String>,
}

impl Roster {
    pub fn new(room_jid: &str, own_endpoint: &str) -> Roster {
        Roster {
            room_jid: room_jid.to_string(),
            own: own_endpoint.to_string(),
            members: Vec::new(),
            dominant: None,
            raised: Vec::new(),
        }
    }

    /// Apply one MUC presence. Returns whether the **Participant**s changed.
    pub fn on_presence(&mut self, e: &Elem) -> bool {
        let Some(endpoint) = self.occupant(e) else {
            return false;
        };
        if e.a("type") == "unavailable" {
            let before = self.members.len();
            self.members.retain(|m| m.endpoint != endpoint);
            return self.members.len() != before;
        }
        let nick = e
            .child("nick")
            .map(|n| n.text.trim().to_string())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| endpoint.clone());
        let (muted, camera) = media_state(e, &endpoint);
        let hand = e
            .child("jitsi_participant_raisedHand")
            .is_some_and(|h| !h.text.trim().is_empty());
        let member = Member {
            endpoint,
            nick,
            muted,
            camera,
            hand,
        };
        let known = self
            .members
            .iter_mut()
            .find(|m| m.endpoint == member.endpoint);
        if member.hand && !known.as_ref().is_some_and(|k| k.hand) {
            self.raised.push(member.endpoint.clone());
        }
        match known {
            Some(known) => {
                let changed = (&known.nick, known.muted, known.camera)
                    != (&member.nick, member.muted, member.camera);
                *known = member;
                changed
            }
            None => {
                self.members.push(member);
                true
            }
        }
    }

    /// The endpoint id of another **Participant**'s presence in this room.
    fn occupant(&self, e: &Elem) -> Option<String> {
        if e.name != "presence" || e.a("type") == "error" {
            return None;
        }
        let resource = e
            .a("from")
            .strip_prefix(&self.room_jid)?
            .strip_prefix('/')?;
        if resource.is_empty() || resource == self.own || resource == FOCUS {
            return None;
        }
        Some(resource.to_string())
    }

    /// The **Participant**s who raised their hand since the last call.
    pub fn take_raised_hands(&mut self) -> Vec<String> {
        std::mem::take(&mut self.raised)
    }

    /// Our own MUC resource.
    pub fn own_endpoint(&self) -> &str {
        &self.own
    }

    /// The nick of the **Participant** with this endpoint id, if they are in the room.
    pub fn nick_of(&self, endpoint: &str) -> Option<String> {
        self.members
            .iter()
            .find(|m| m.endpoint == endpoint)
            .map(|m| m.nick.clone())
    }

    /// The endpoint ids of the **Participant**s now in the room.
    pub fn endpoints(&self) -> Vec<String> {
        self.members.iter().map(|m| m.endpoint.clone()).collect()
    }

    /// One tile per **Participant**, keyed by endpoint id.
    pub fn surface(&self) -> CallMediaSurface {
        CallMediaSurface {
            tiles: self
                .members
                .iter()
                .map(|m| CallTile {
                    participant: Participant {
                        id: m.endpoint.clone(),
                        display_name: m.nick.clone(),
                        email: None,
                    },
                })
                .collect(),
            shared_screen: None,
        }
    }
}

impl Roster {
    /// Mute and camera per **Participant**.
    pub fn marks(&self) -> CallParticipantMarks {
        CallParticipantMarks {
            states: self
                .members
                .iter()
                .map(|m| CallParticipantState {
                    participant_id: m.endpoint.clone(),
                    muted: m.muted,
                    camera: m.camera,
                })
                .collect(),
            dominant_speaker: self.dominant.clone(),
        }
    }

    /// Apply one bridge channel message. Returns whether the dominant speaker changed.
    pub fn on_bridge(&mut self, message: &serde_json::Value) -> bool {
        if message["colibriClass"] != "DominantSpeakerEndpointChangeEvent" {
            return false;
        }
        let speaker = message["dominantSpeakerEndpoint"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(String::from);
        let changed = speaker != self.dominant;
        self.dominant = speaker;
        changed
    }
}

/// `(muted, camera)` from the presence `SourceInfo` (`<endpoint>-a0`, `<endpoint>-v0`), else from
/// the older `<audiomuted>` / `<videomuted>`. A **Participant** without a microphone source is
/// muted; one without an unmuted camera source has the camera off.
fn media_state(e: &Elem, endpoint: &str) -> (bool, bool) {
    let info = e
        .child("SourceInfo")
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s.text).ok());
    let Some(sources) = info.as_ref().and_then(|v| v.as_object()) else {
        let flag = |name: &str| e.child(name).is_some_and(|f| f.text.trim() == "true");
        return (flag("audiomuted"), !flag("videomuted"));
    };
    let live = |kind: &str| {
        sources.iter().any(|(name, state)| {
            name.strip_prefix(endpoint)
                .and_then(|rest| rest.strip_prefix('-'))
                .is_some_and(|rest| rest.starts_with(kind))
                && state["muted"] != serde_json::Value::Bool(true)
                && state["videoType"].as_str() != Some("desktop")
        })
    };
    (!live("a"), live("v"))
}
