use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodayUnreadColumn {
    pub rows: Vec<TodayUnreadRow>,
    pub show_all_chats: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodayUnreadRow {
    pub conversation_id: String,
    pub title: String,
    pub account_badge: String,
    pub unread_count: u32,
    pub latest_line: String,
}

impl HubController {
    pub fn today_unread_column(&self) -> TodayUnreadColumn {
        let unread: Vec<&ConversationSummary> = self
            .visible_conversations()
            .into_iter()
            .filter(|chat| chat.unread_count > 0)
            .collect();
        let show_all_chats = unread.len() > 5;
        let rows = unread
            .into_iter()
            .take(5)
            .map(|chat| TodayUnreadRow {
                conversation_id: chat.id.clone(),
                title: chat.title.clone(),
                account_badge: self.account_display_name(&chat.account_id),
                unread_count: chat.unread_count,
                latest_line: chat.latest_line.clone(),
            })
            .collect();
        TodayUnreadColumn {
            rows,
            show_all_chats,
        }
    }

    pub fn open_today_all_chats(&mut self) {
        self.section = HubSection::Chats;
    }

    pub fn open_today_unread(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        self.open_conversation(conversation_id)?;
        self.section = HubSection::Chats;
        Ok(())
    }
}
