//! Which of our own devices the organizer of a meeting turned off (hub-upstream-ui-ports 27).

use calling::{AttendeeLimits, CallUpdate, MeetingCapability, MeetingRole, Modality};
use xbabel_core::{CallEvent, TurnedOffForMe};

/// What one **Call** said about the rights of this **Account** so far.
#[derive(Default)]
pub(super) struct OrganizerLimits {
    capability: MeetingCapability,
    /// The limits of this **Account**, while it is an attendee. Nobody limits the others.
    attendee: Option<AttendeeLimits>,
    told: TurnedOffForMe,
}

impl OrganizerLimits {
    /// The event for the **Hub**, when `update` changes what this **Account** may use.
    pub(super) fn hear(&mut self, update: &CallUpdate, own_mri: &str) -> Option<CallEvent> {
        match update {
            CallUpdate::Capability(capability) => self.capability = *capability,
            CallUpdate::Roster(entries) => {
                let own = entries.iter().find(|entry| entry.mri == own_mri)?;
                self.attendee =
                    (own.role == Some(MeetingRole::Attendee)).then(|| own.limits.clone());
            }
            _ => return None,
        }
        let off = |modality| {
            self.attendee
                .as_ref()
                .is_some_and(|limits| !calling::modality_allowed(modality, self.capability, limits))
        };
        let now = TurnedOffForMe {
            microphone: off(Modality::Mic),
            camera: off(Modality::Camera),
        };
        (std::mem::replace(&mut self.told, now) != now).then_some(CallEvent::TurnedOffForMe(now))
    }
}
