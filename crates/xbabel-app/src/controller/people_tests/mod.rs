use super::*;
use xbabel_core::{AddressBookEntry, MailMessage};
use xbabel_store::SqliteHubStore;

fn boot_hub() -> HubController {
    let store = SqliteHubStore::open_in_memory().expect("store");
    HubController::boot_with_secrets(
        HubConfig::default(),
        None,
        Box::new(store),
        Box::new(InMemorySecretStore::default()),
    )
    .expect("boot")
}

fn ada_with_org_conversation() -> (HubController, PersonId) {
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("teams-org".into()),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        }]);
    hub.set_context_filter(ContextFilter::Work);
    hub.cached_conversations.push(ConversationSummary {
        id: "19:ada".into(),
        account_id: AccountId("teams-org".into()),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Ada".into(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: Some("ada@work.example".into()),
        direct_participant_id: None,
    });
    let person_id = hub.personen_list()[0].person_id.clone();
    (hub, person_id)
}

fn assert_arbeit_chat_path(buttons: &[PersonPathButton]) {
    assert!(
        buttons.iter().any(|button| {
            button.label == "Arbeit"
                && matches!(
                    &button.path,
                    PersonPath::Chat { account_id }
                        if account_id == &AccountId("teams-org".into())
                )
        }),
        "expected a chat path labeled with the Account Hub name"
    );
}

struct ListingChat {
    account_id: AccountId,
}

impl ChatProvider for ListingChat {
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
        Ok(Vec::new())
    }
    fn send_text(&mut self, _conversation_id: &str, _text: &str) -> Result<(), ProviderError> {
        Ok(())
    }
    fn mark_read(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Ok(())
    }
}

struct ReadyCall {
    account_id: AccountId,
    state: Option<CallState>,
}

impl CallProvider for ReadyCall {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }
    fn call_state(&self) -> Option<CallState> {
        self.state
    }
    fn place_call(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        self.state = Some(CallState::Connected);
        Ok(())
    }
    fn place_call_with_media(
        &mut self,
        conversation_id: &str,
        _media: xbabel_core::CallStartMedia,
    ) -> Result<(), ProviderError> {
        self.place_call(conversation_id)
    }
    fn answer(&mut self) -> Result<(), ProviderError> {
        Ok(())
    }
    fn reject(&mut self) -> Result<(), ProviderError> {
        Ok(())
    }
    fn hangup(&mut self) -> Result<(), ProviderError> {
        self.state = Some(CallState::Ended);
        Ok(())
    }
    fn set_muted(&mut self, _muted: bool) -> Result<(), ProviderError> {
        Ok(())
    }
}

mod address;
mod address_2;
mod address_3;
mod detail;
mod neuer;
mod sheet;
mod sheet_2;
mod sheet_3;
mod sheet_4;
mod shell;
