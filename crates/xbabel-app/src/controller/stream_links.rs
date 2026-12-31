//! The links of the open stream: which words of a message a click opens, and where they lead.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use xbabel_core::{
    AccountId, ChatLine, MessageLink, NOT_A_WEB_LINK, ProviderKind, TeamsMessageLink, UrlOpener,
    bare_web_links, is_web_link, teams_message_link,
};

use super::chats::HistoryMark;
use super::stream::Stream;
use super::{HubController, HubSection, SessionUse};

impl HubController {
    /// Opens a link of the stream: a Teams message the **Hub** lists in the **Hub**, everything
    /// else in the browser. Only a web address reaches `opener`; a refused or failed open is the
    /// chat status.
    pub(crate) fn open_stream_link(&mut self, target: &str, opener: &dyn UrlOpener) {
        if teams_message_link(target).is_some_and(|link| self.open_linked_message(link)) {
            return;
        }
        let opened = if is_web_link(target) {
            opener.open_url(target).map_err(|err| err.to_string())
        } else {
            Err(NOT_A_WEB_LINK.to_string())
        };
        if let Err(raw) = opened {
            self.note_link_not_opened(raw);
        }
    }

    /// Opens the **Conversation** or **Channel** of `link` and remembers the message to show.
    /// `false` when no **Account** lists it or can open it.
    pub(super) fn open_linked_message(&mut self, link: TeamsMessageLink) -> bool {
        let id = &link.conversation_id;
        let Some((account_id, _)) = self.teams_row_listing(id) else {
            return false;
        };
        let shown = self.is_open_on(&account_id, id) && self.open_history_shows(&link.message_id);
        if !shown && self.open_teams_row(id).is_none() {
            return false;
        }
        self.clear_linked_message_not_loaded();
        self.open_history.linked_message = Some(link);
        true
    }

    /// Opens the **Conversation** or **Channel** `id` in its section. `None` when no **Account**
    /// lists it or can open it.
    pub(super) fn open_teams_row(&mut self, id: &str) -> Option<()> {
        let (account_id, section) = self.teams_row_listing(id)?;
        let opened = if section == HubSection::Channels {
            self.open_account_channel(&account_id, id)
        } else {
            self.open_account_conversation(&account_id, id)
        };
        opened.ok()?;
        self.set_section(section);
        Some(())
    }

    /// The Teams **Account** that lists `id` and can open it now, and the rail icon of the row.
    /// The **Account** of the open **Conversation** goes before the others.
    fn teams_row_listing(&self, id: &str) -> Option<(AccountId, HubSection)> {
        let conversations = self
            .visible_conversations()
            .into_iter()
            .filter(|chat| chat.id == id)
            .map(|chat| (chat.account_id.clone(), Stream::icon_for(chat.kind)));
        let channels = self
            .visible_channels()
            .into_iter()
            .filter(|channel| channel.id == id)
            .map(|channel| (channel.account_id.clone(), HubSection::Channels));
        let mut rows: Vec<_> = conversations
            .chain(channels)
            .filter(|(account_id, _)| self.can_open_teams_row(account_id))
            .collect();
        rows.sort_by_key(|(account_id, _)| {
            self.selected_conversation_account.as_ref() != Some(account_id)
        });
        rows.into_iter().next()
    }

    pub(super) fn can_open_teams_row(&self, account_id: &AccountId) -> bool {
        matches!(
            self.provider_of_account(account_id),
            ProviderKind::TeamsOrg | ProviderKind::TeamsPersonal
        ) && matches!(
            self.session_use(account_id),
            SessionUse::TeamsClient | SessionUse::InCall
        ) && self.has_chat_provider(account_id)
    }

    /// Whether the open stream paints the message; a deleted one it does not.
    fn open_history_shows(&self, message_id: &str) -> bool {
        self.open_thread.as_ref().is_some_and(|open| {
            open.lines
                .iter()
                .any(|line| line.id == message_id && !line.deleted)
        })
    }

    /// The linked message the open stream scrolls to now, once. It waits for the history that
    /// opening loads.
    pub(crate) fn linked_message_to_show(&mut self) -> Option<String> {
        self.linked_message_waits_no_more(true)
    }

    /// The history of the open **Conversation** landed: a linked message it does not hold goes on
    /// the status line.
    pub(in crate::controller) fn report_linked_message_not_loaded(&mut self) {
        if self.linked_message_waits_no_more(false).is_some() {
            self.note_linked_message_not_loaded();
        }
    }

    /// Takes the linked message when its history is there and it is in there, or not (`shown`).
    /// After a failed load it waits on for a retry, unless the held lines have it.
    fn linked_message_waits_no_more(&mut self, shown: bool) -> Option<String> {
        let linked = self.open_history.linked_message.as_ref()?;
        let open = self.open_thread.as_ref()?;
        let waits = match self.open_history_mark() {
            Some(HistoryMark::Loading) => true,
            Some(HistoryMark::CouldNotLoad) => !shown,
            None => false,
        };
        if waits
            || open.conversation_id != linked.conversation_id
            || self.open_history_shows(&linked.message_id) != shown
        {
            return None;
        }
        self.open_history
            .linked_message
            .take()
            .map(|linked| linked.message_id)
    }
}

/// The links of the open **Conversation**'s messages, so that painting it again reads no text.
#[derive(Default)]
pub(crate) struct FoundLinks(RefCell<Found>);

#[derive(Default)]
struct Found {
    conversation_id: String,
    /// By message id.
    messages: HashMap<String, Read>,
}

/// What was read of one message, and what it holds.
struct Read {
    body: String,
    named: Vec<MessageLink>,
    links: Arc<[MessageLink]>,
}

impl FoundLinks {
    /// The links of `line`, read once for as long as its words and named links stay.
    pub(crate) fn of(&self, conversation_id: &str, line: &ChatLine) -> Arc<[MessageLink]> {
        let mut found = self.0.borrow_mut();
        if found.conversation_id != conversation_id {
            found.conversation_id = conversation_id.to_string();
            found.messages.clear();
        }
        if let Some(read) = found.messages.get(&line.id)
            && read.body == line.body
            && read.named == line.links
        {
            return Arc::clone(&read.links);
        }
        let links: Arc<[MessageLink]> = links_of(&line.body, &line.links).into();
        found.messages.insert(
            line.id.clone(),
            Read {
                body: line.body.clone(),
                named: line.links.clone(),
                links: Arc::clone(&links),
            },
        );
        links
    }
}

/// The links of one message as the stream paints them. Words the **Provider** names lead where it
/// says, whatever they read as; an address it names that is no web address opens nothing, and its
/// words are not read again.
fn links_of(body: &str, named: &[MessageLink]) -> Vec<MessageLink> {
    let named: Vec<&MessageLink> = named
        .iter()
        .filter(|link| body.get(link.range.clone()).is_some())
        .collect();
    let mut links: Vec<MessageLink> = named
        .iter()
        .filter(|link| is_web_link(&link.target))
        .map(|&link| link.clone())
        .collect();
    let apart = |range: &Range<usize>| {
        named
            .iter()
            .all(|link| range.end <= link.range.start || range.start >= link.range.end)
    };
    links.extend(
        bare_web_links(body)
            .into_iter()
            .filter(apart)
            .map(|range| MessageLink {
                target: body[range.clone()].to_string(),
                range,
            }),
    );
    links.sort_by_key(|link| link.range.start);
    links
}
