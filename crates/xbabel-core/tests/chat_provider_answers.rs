//! ChatProvider answers for the conversation list, the open stream, and load-more.
//! No page number, no Hub, no browser.

use xbabel_core::{
    AccountId, ChatLine, ChatProvider, ContextKind, ConversationKind, ConversationSummary,
    ProviderError, SessionHealth,
};

struct PagedChat {
    pages: Vec<Vec<ConversationSummary>>,
}

impl PagedChat {
    fn two_pages() -> Self {
        Self {
            pages: vec![
                vec![summary("19:ada_me@unq.gbl.spaces", "Ada Lovelace")],
                vec![summary("19:grace_me@unq.gbl.spaces", "Grace Hopper")],
            ],
        }
    }
}

fn summary(id: &str, title: &str) -> ConversationSummary {
    ConversationSummary {
        id: id.into(),
        account_id: AccountId("paged".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: title.into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }
}

impl ChatProvider for PagedChat {
    fn account_id(&self) -> &AccountId {
        &self.pages[0][0].account_id
    }

    fn session_health(&self) -> SessionHealth {
        SessionHealth::Connected
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(self.pages.first().cloned().unwrap_or_default())
    }

    fn conversation_list(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        let mut listed = self.list_conversations()?;
        for page in self.pages.iter().skip(1) {
            listed.extend(page.iter().cloned());
        }
        Ok(listed)
    }

    fn load_more_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(self.pages.get(1).cloned().unwrap_or_default())
    }

    fn has_conversation_page(&self, page: u32) -> bool {
        page >= 1 && (page as usize) <= self.pages.len()
    }

    fn list_conversation_page(&self, page: u32) -> Result<Vec<ConversationSummary>, ProviderError> {
        self.pages
            .get((page as usize).saturating_sub(1))
            .cloned()
            .ok_or_else(|| ProviderError::new("keine weitere Conversation-Seite"))
    }

    fn latest_messages(&self, _conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(Vec::new())
    }

    fn send_text(&mut self, _conversation_id: &str, _text: &str) -> Result<(), ProviderError> {
        Ok(())
    }

    fn mark_read(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Ok(())
    }
}

#[test]
fn chat_provider_lists_every_held_page_without_a_page_number() {
    let chat = PagedChat::two_pages();

    let listed = chat
        .conversation_list()
        .expect("conversation list without a page number");

    assert_eq!(
        listed
            .iter()
            .map(|row| row.title.as_str())
            .collect::<Vec<_>>(),
        vec!["Ada Lovelace", "Grace Hopper"]
    );
}

struct StreamChat {
    account_id: AccountId,
    older: Vec<ChatLine>,
    latest: Vec<ChatLine>,
}

impl ChatProvider for StreamChat {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        SessionHealth::Connected
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(Vec::new())
    }

    fn latest_messages(&self, _conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(self.latest.clone())
    }

    fn older_messages(&self, _conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(self.older.clone())
    }

    fn send_text(&mut self, _conversation_id: &str, _text: &str) -> Result<(), ProviderError> {
        Ok(())
    }

    fn mark_read(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Ok(())
    }
}

#[test]
fn chat_provider_open_stream_returns_held_lines_without_a_page_number() {
    let chat = StreamChat {
        account_id: AccountId("paged".into()),
        older: vec![ChatLine::plain("1000", "earlier line")],
        latest: vec![ChatLine::plain("2000", "newest line")],
    };

    let lines = chat
        .open_stream("19:ada_me@unq.gbl.spaces")
        .expect("open stream without a page number");

    assert_eq!(
        lines
            .iter()
            .map(|line| line.body.as_str())
            .collect::<Vec<_>>(),
        vec!["earlier line", "newest line"]
    );
}

struct NewestOnly {
    account_id: AccountId,
    latest: Vec<ChatLine>,
}

impl ChatProvider for NewestOnly {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        SessionHealth::Connected
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(Vec::new())
    }

    fn latest_messages(&self, _conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(self.latest.clone())
    }

    fn send_text(&mut self, _conversation_id: &str, _text: &str) -> Result<(), ProviderError> {
        Ok(())
    }

    fn mark_read(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Ok(())
    }
}

#[test]
fn chat_provider_open_stream_keeps_newest_lines_when_no_older_lines_are_held() {
    let chat = NewestOnly {
        account_id: AccountId("paged".into()),
        latest: vec![ChatLine::plain("2000", "newest line")],
    };

    let lines = chat
        .open_stream("19:ada_me@unq.gbl.spaces")
        .expect("open stream when no older lines are held");

    assert_eq!(
        lines
            .iter()
            .map(|line| line.body.as_str())
            .collect::<Vec<_>>(),
        vec!["newest line"]
    );
}

#[test]
fn chat_provider_loads_the_older_conversations_without_a_page_number() {
    let chat = PagedChat::two_pages();

    let more = chat
        .load_more_conversations()
        .expect("load-more without a page number");

    assert_eq!(more.len(), 1);
    assert_eq!(more[0].id, "19:grace_me@unq.gbl.spaces");
    assert_eq!(more[0].title, "Grace Hopper");
}

struct PagedDefault {
    pages: Vec<Vec<ConversationSummary>>,
}

impl PagedDefault {
    fn two_pages() -> Self {
        Self {
            pages: vec![
                vec![summary("19:ada_me@unq.gbl.spaces", "Ada Lovelace")],
                vec![summary("19:grace_me@unq.gbl.spaces", "Grace Hopper")],
            ],
        }
    }
}

impl ChatProvider for PagedDefault {
    fn account_id(&self) -> &AccountId {
        &self.pages[0][0].account_id
    }

    fn session_health(&self) -> SessionHealth {
        SessionHealth::Connected
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(self.pages.first().cloned().unwrap_or_default())
    }

    fn has_conversation_page(&self, page: u32) -> bool {
        page >= 1 && (page as usize) <= self.pages.len()
    }

    fn list_conversation_page(&self, page: u32) -> Result<Vec<ConversationSummary>, ProviderError> {
        self.pages
            .get((page as usize).saturating_sub(1))
            .cloned()
            .ok_or_else(|| ProviderError::new("keine weitere Conversation-Seite"))
    }

    fn latest_messages(&self, _conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(Vec::new())
    }

    fn send_text(&mut self, _conversation_id: &str, _text: &str) -> Result<(), ProviderError> {
        Ok(())
    }

    fn mark_read(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Ok(())
    }
}

#[test]
fn chat_provider_conversation_list_does_not_read_a_page_number() {
    let chat = PagedDefault::two_pages();

    let listed = chat
        .conversation_list()
        .expect("conversation list without reading a page number");

    assert_eq!(
        listed
            .iter()
            .map(|row| row.title.as_str())
            .collect::<Vec<_>>(),
        vec!["Ada Lovelace"]
    );
}

#[test]
fn chat_provider_load_more_does_not_read_a_page_number() {
    let chat = PagedDefault::two_pages();

    let more = chat
        .load_more_conversations()
        .expect("load-more without reading a page number");

    assert!(more.is_empty());
}

#[test]
fn chat_provider_page_methods_still_answer_one_older_page() {
    let chat = PagedChat::two_pages();

    let newest = chat.list_conversations().expect("page 1");
    assert_eq!(newest.len(), 1);
    assert_eq!(newest[0].title, "Ada Lovelace");

    let older = chat.list_conversation_page(2).expect("page 2");
    assert_eq!(older.len(), 1);
    assert_eq!(older[0].id, "19:grace_me@unq.gbl.spaces");
    assert_eq!(older[0].title, "Grace Hopper");
}
