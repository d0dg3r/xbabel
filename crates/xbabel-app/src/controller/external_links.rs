//! An `msteams:` link from another application: it opens a stream or shows a meeting, and never
//! joins, calls or sends. The text of a link reaches no log and no notice.

use super::*;
use xbabel_core::{TeamsLink, teams_link};

/// How long a link waits for the lists of a **Hub** that just started.
const LISTS_WITHIN_SECS: i64 = 60;

/// What the window does with a link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExternalLinkStep {
    /// The stream is open.
    StreamOpened,
    /// **Calls** is open; the address goes into the meeting-link field and waits for the click.
    MeetingShown { url: String },
    /// The open surface stays; the desktop shows why.
    NotOpened {
        summary: &'static str,
        body: &'static str,
    },
}

#[derive(Debug, Default)]
pub(crate) struct ExternalLinks {
    /// The link that waits for a listing, and until when.
    waiting: Option<(TeamsLink, i64)>,
}

impl HubController {
    /// A link arrived. `None` while it waits for the lists of a **Hub** that just started.
    pub fn receive_external_link(
        &mut self,
        text: &str,
        now_epoch_secs: i64,
    ) -> Option<ExternalLinkStep> {
        self.external_links.waiting = None;
        let Some(link) = teams_link(text) else {
            return Some(self.external_link_not_opened(
                "xbabel kann diesen Teams-Link nicht öffnen.",
                "xbabel cannot open this Teams link.",
            ));
        };
        self.external_links.waiting = Some((link, now_epoch_secs + LISTS_WITHIN_SECS));
        self.poll_external_link(now_epoch_secs)
    }

    /// Every tick: open the waiting link once an **Account** lists it.
    pub fn poll_external_link(&mut self, now_epoch_secs: i64) -> Option<ExternalLinkStep> {
        let (link, until) = self.external_links.waiting.clone()?;
        let opened = match &link {
            TeamsLink::Meeting(url) => {
                self.external_links.waiting = None;
                self.set_section(HubSection::Calls);
                return Some(ExternalLinkStep::MeetingShown { url: url.clone() });
            }
            TeamsLink::Message(message) => self.open_linked_message(message.clone()),
            TeamsLink::Conversation(id) => self.open_teams_row(id).is_some(),
        };
        if opened {
            self.external_links.waiting = None;
            return Some(ExternalLinkStep::StreamOpened);
        }
        if now_epoch_secs < until && self.teams_lists_are_coming() {
            return None;
        }
        self.external_links.waiting = None;
        Some(self.external_link_not_opened(
            "Kein Account in xbabel kennt diesen Chat oder Kanal.",
            "No account in xbabel knows this chat or channel.",
        ))
    }

    /// Whether a Teams **Account** has no list yet or cannot open a row yet.
    fn teams_lists_are_coming(&self) -> bool {
        self.config
            .accounts
            .iter()
            .filter(|account| {
                matches!(
                    account.provider,
                    ProviderKind::TeamsOrg | ProviderKind::TeamsPersonal
                )
            })
            .any(|account| {
                let listed = self
                    .cached_conversations
                    .iter()
                    .any(|chat| chat.account_id == account.id);
                !listed || !self.can_open_teams_row(&account.id)
            })
    }

    fn external_link_not_opened(
        &self,
        german: &'static str,
        english: &'static str,
    ) -> ExternalLinkStep {
        ExternalLinkStep::NotOpened {
            summary: self.phrase("Link nicht geöffnet", "Link not opened"),
            body: self.phrase(german, english),
        }
    }
}
