//! A click on the avatar beside a message opens the card of who wrote it.

use super::instant_pair::InstantPair;
use super::*;
use xbabel_core::{
    AccountId, ChatLine, ChatProvider, ContextKind, ConversationKind, ConversationSummary,
    ProviderError, ProviderKind, SessionHealth,
};
use xbabel_store::{AccountConfig, HubConfig, SqliteHubStore};

const GROUP: &str = "19:group@thread.v2";
const NOW: i64 = 1_796_126_400;

struct GroupChat {
    account_id: AccountId,
    /// Domain of Ada's address on this **Account**.
    domain: &'static str,
}

impl GroupChat {
    fn row(&self, id: &str, kind: ConversationKind, person: Option<&str>) -> ConversationSummary {
        ConversationSummary {
            id: id.into(),
            account_id: self.account_id.clone(),
            context: ContextKind::Work,
            kind,
            title: if person.is_some() { "Ada" } else { "Team" }.into(),
            unread_count: 0,
            latest_line: "hi".into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: person.map(|_| format!("ada@{}", self.domain)),
            direct_participant_id: person.map(Into::into),
        }
    }
}

fn from(id: &str, sender: &str, name: &str) -> ChatLine {
    ChatLine::plain(id, "hi").with_sender(Some(sender.to_string()), Some(name.to_string()))
}

impl ChatProvider for GroupChat {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }
    fn session_health(&self) -> SessionHealth {
        SessionHealth::Connected
    }
    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(vec![
            self.row(GROUP, ConversationKind::Group, None),
            self.row("19:ada", ConversationKind::Direct, Some("8:orgid:ada")),
        ])
    }
    fn has_conversation_list(&self) -> bool {
        true
    }
    fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(vec![
            from("1000", "8:orgid:ada", "Ada"),
            from("1001", "8:orgid:other-ada", "Ada"),
            ChatLine {
                from_self: true,
                ..from("1002", "8:orgid:ada", "Me")
            },
        ])
    }
    fn send_text(&mut self, _: &str, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }
    fn mark_read(&mut self, _: &str) -> Result<(), ProviderError> {
        Ok(())
    }
}

/// Two **Account**s list the same group and Ada, each with its own address of hers.
fn group_open_on(account: &str) -> HubController {
    let accounts = [("one", "one.example"), ("two", "two.example")];
    let config = HubConfig {
        accounts: accounts
            .map(|(id, _)| AccountConfig {
                id: AccountId(id.into()),
                display_name: id.into(),
                provider: ProviderKind::TeamsOrg,
                context: ContextKind::Work,
            })
            .to_vec(),
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    for (id, domain) in accounts {
        hub.attach_chat_provider(Box::new(InstantPair::new(GroupChat {
            account_id: AccountId(id.into()),
            domain,
        })));
    }
    hub.refresh_live_inbox();
    hub.open_account_conversation(&AccountId(account.into()), GROUP)
        .expect("open");
    hub.settle_open_history();
    hub
}

#[test]
fn the_card_shows_the_author_on_the_account_of_the_open_conversation() {
    for (account, email) in [("one", "ada@one.example"), ("two", "ada@two.example")] {
        let mut hub = group_open_on(account);
        hub.open_person_sheet_from_message("1000", NOW);
        let sheet = hub.person_sheet().expect("card");
        assert_eq!(
            (sheet.display_name.as_str(), sheet.email.as_deref()),
            ("Ada", Some(email))
        );
    }
}

#[test]
fn closing_the_card_returns_to_the_open_stream() {
    let mut hub = group_open_on("one");
    hub.open_person_sheet_from_message("1000", NOW);
    assert!(hub.open_thread.is_some());
    hub.close_person_sheet();
    assert!(hub.person_sheet().is_none());
    assert_eq!(
        hub.open_thread
            .as_ref()
            .map(|open| open.conversation_id.as_str()),
        Some(GROUP)
    );
}

#[test]
fn somebody_unknown_with_the_same_name_or_the_user_opens_no_card() {
    let mut hub = group_open_on("one");
    for message_id in ["1001", "1002", "not-there"] {
        hub.open_person_sheet_from_message(message_id, NOW);
        assert!(hub.person_sheet().is_none(), "{message_id}");
        assert!(hub.shown_status_error().is_none());
    }
}
