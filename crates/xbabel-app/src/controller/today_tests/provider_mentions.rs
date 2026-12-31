//! Rows a **Provider** names itself, through the list refresh (today-mentions).

use super::*;
use std::sync::{Arc, Mutex};

/// A **Provider** whose refresh ends when the test says so.
#[derive(Clone, Default)]
struct Named {
    account: String,
    kind: Option<ConversationKind>,
    mentioned: Arc<Mutex<Vec<String>>>,
    /// `None` while the refresh, and with it the feed read, still runs.
    finished: Arc<Mutex<Option<Vec<ConversationSummary>>>>,
    running: Arc<Mutex<bool>>,
    id: Option<AccountId>,
}

impl Named {
    fn new(account: &str, kind: ConversationKind) -> Self {
        Self {
            account: account.into(),
            kind: Some(kind),
            id: Some(AccountId(account.into())),
            ..Self::default()
        }
    }

    fn finish(&self, unread: u32, mentioned: &[&str]) {
        *self.mentioned.lock().unwrap() = mentioned.iter().map(|id| id.to_string()).collect();
        *self.finished.lock().unwrap() = Some(vec![ConversationSummary {
            id: "row".into(),
            account_id: AccountId(self.account.clone()),
            context: ContextKind::Work,
            kind: self.kind.unwrap_or(ConversationKind::Group),
            title: "Row".into(),
            unread_count: unread,
            latest_line: String::new(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: None,
            direct_participant_id: None,
        }]);
    }
}

impl ChatProvider for Named {
    fn account_id(&self) -> &AccountId {
        self.id.as_ref().expect("account")
    }
    fn session_health(&self) -> SessionHealth {
        SessionHealth::Connected
    }
    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(Vec::new())
    }
    fn list_channels(&self) -> Result<Vec<ChannelSummary>, ProviderError> {
        Ok(vec![ChannelSummary {
            id: "channel".into(),
            account_id: self.account_id().clone(),
            title: "Channel".into(),
            unread_count: 1,
            latest_line: String::new(),
            team_id: None,
            image: None,
        }])
    }
    fn mentioned_rows(&self) -> Vec<String> {
        self.mentioned.lock().unwrap().clone()
    }
    fn begin_background_inbox_refresh(&self) -> bool {
        *self.running.lock().unwrap() = true;
        true
    }
    fn background_inbox_refresh_pending(&self) -> bool {
        *self.running.lock().unwrap()
    }
    fn take_background_inbox_refresh(
        &self,
    ) -> Option<Result<Vec<ConversationSummary>, ProviderError>> {
        let rows = self.finished.lock().unwrap().take()?;
        *self.running.lock().unwrap() = false;
        Some(Ok(rows))
    }
    fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(Vec::new())
    }
    fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }
    fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }
}

fn hub_with(provider: &Named) -> HubController {
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: provider.account_id().clone(),
            display_name: "Work".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.attach_chat_provider(Box::new(provider.clone()));
    hub
}

fn refresh(hub: &mut HubController) {
    hub.refresh_live_inbox_at(12);
    hub.apply_background_inbox_refresh(12);
}

fn on_today(hub: &HubController) -> Vec<String> {
    let rows = hub.today_unread_column().rows;
    rows.into_iter().map(|row| row.conversation_id).collect()
}

#[test]
fn the_named_group_meeting_chat_and_channel_are_on_today() {
    for kind in [ConversationKind::Group, ConversationKind::MeetingChat] {
        let provider = Named::new("work", kind);
        let mut hub = hub_with(&provider);
        provider.finish(1, &[]);
        refresh(&mut hub);
        assert!(on_today(&hub).is_empty(), "{kind:?}: nothing named");

        provider.finish(1, &["row", "channel"]);
        refresh(&mut hub);
        let mut rows = on_today(&hub);
        rows.sort();
        assert_eq!(rows, ["channel", "row"], "{kind:?}");

        provider.finish(1, &[]);
        refresh(&mut hub);
        assert!(on_today(&hub).is_empty(), "{kind:?}: read elsewhere");
    }
}

#[test]
fn a_row_that_is_read_leaves_today_while_the_provider_still_names_it() {
    let provider = Named::new("work", ConversationKind::Group);
    let mut hub = hub_with(&provider);
    provider.finish(2, &["row"]);
    refresh(&mut hub);
    assert_eq!(on_today(&hub), ["row"]);

    hub.open_account_conversation(&AccountId("work".into()), "row")
        .expect("open");
    hub.set_section(HubSection::Today);
    provider.finish(0, &["row"]);
    refresh(&mut hub);
    assert!(on_today(&hub).is_empty());
}

#[test]
fn the_tick_does_not_wait_for_a_refresh_that_still_runs() {
    let provider = Named::new("work", ConversationKind::Group);
    let mut hub = hub_with(&provider);
    provider.finish(1, &["row"]);
    refresh(&mut hub);

    // The next refresh runs: the tick comes back and the named row stays.
    refresh(&mut hub);
    assert!(provider.background_inbox_refresh_pending());
    assert_eq!(on_today(&hub), ["row"]);
}

#[test]
fn a_refresh_of_one_account_keeps_the_rows_of_another() {
    let (work, other) = (
        Named::new("work", ConversationKind::Group),
        Named::new("other", ConversationKind::Group),
    );
    let mut hub = hub_with(&work);
    hub.config.accounts.push(AccountConfig {
        id: AccountId("other".into()),
        display_name: "Other".into(),
        provider: ProviderKind::TeamsPersonal,
        context: ContextKind::Work,
    });
    hub.attach_chat_provider(Box::new(other.clone()));
    work.finish(1, &["row"]);
    other.finish(1, &["row"]);
    refresh(&mut hub);
    assert_eq!(on_today(&hub).len(), 2);

    other.finish(1, &[]);
    refresh(&mut hub);
    assert_eq!(on_today(&hub), ["row"]);
}
