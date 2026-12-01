use super::*;

impl HubController {
    pub fn visible_conversations(&self) -> Vec<&ConversationSummary> {
        let mut visible: Vec<&ConversationSummary> = self
            .cached_conversations
            .iter()
            .filter(|chat| self.context_filter.matches(chat.context))
            .collect();
        visible.sort_by(|left, right| left.title.cmp(&right.title));
        visible
    }

    pub fn account_display_name(&self, account_id: &AccountId) -> String {
        self.config
            .accounts
            .iter()
            .find(|account| &account.id == account_id)
            .map(|account| account.display_name.clone())
            .unwrap_or_else(|| account_id.0.clone())
    }
}
