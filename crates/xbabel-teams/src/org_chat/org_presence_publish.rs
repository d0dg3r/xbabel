//! The live Org **Session**'s Presence publisher, handed to the **Hub** once.

use super::TeamsOrgLibraryChat;
use crate::org_presence::OrgPresencePublisher;

impl TeamsOrgLibraryChat {
    /// Carry a Presence publisher for the Hub (a fake `CardTransport` in Hub tests).
    pub fn with_presence_publisher(mut self, publisher: OrgPresencePublisher) -> Self {
        self.presence_publisher = Some(publisher);
        self
    }

    /// The Hub takes the publisher once, when this live ChatProvider attaches.
    pub fn take_presence_publisher(&mut self) -> Option<OrgPresencePublisher> {
        self.presence_publisher.take()
    }
}
