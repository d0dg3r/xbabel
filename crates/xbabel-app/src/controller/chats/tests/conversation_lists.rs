//! Chats, Groups, and Channels lists (obsidian-craft-pass-2 ticket 04): row titles, the
//! Channels filter, the Channel row meta, and the Groups rail icon.

use super::*;
use crate::surface::LucideIcon;

fn work_hub() -> (HubController, AccountId) {
    let work = AccountId("work".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: work.clone(),
            display_name: "Arbeit".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let hub = HubController::boot(config, Box::new(store)).expect("boot");
    (hub, work)
}

#[test]
fn groups_rail_icon_is_messages_square_and_personen_keep_users() {
    let (hub, _) = work_hub();
    let icon_of = |section: HubSection| {
        hub.area_rail()
            .into_iter()
            .find(|entry| entry.section == section)
            .map(|entry| entry.icon.lucide_icon())
    };
    assert_eq!(
        icon_of(HubSection::Groups),
        Some(LucideIcon::MessagesSquare)
    );
    assert_eq!(icon_of(HubSection::Personen), Some(LucideIcon::Users));
}

fn nameless_group(account_id: &AccountId, id: &str) -> ConversationSummary {
    ConversationSummary {
        kind: ConversationKind::Group,
        title: "  ".into(),
        ..direct_summary(account_id, id, ContextKind::Work, 0)
    }
}

#[test]
fn a_nameless_conversation_without_participants_reads_untitled_chat() {
    let (mut hub, work) = work_hub();
    hub.cached_conversations = vec![nameless_group(&work, "19:empty")];
    hub.set_section(HubSection::Groups);
    hub.set_interface_language(InterfaceLanguage::German)
        .expect("de");
    assert_eq!(hub.group_list_rows()[0].title, "Unbenannter Chat");
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("en");
    assert_eq!(hub.group_list_rows()[0].title, "Untitled chat");
}

struct SpokenGroup {
    account_id: AccountId,
    conversations: Vec<ConversationSummary>,
}

impl ChatProvider for SpokenGroup {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> xbabel_core::SessionHealth {
        xbabel_core::SessionHealth::Connected
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, xbabel_core::ProviderError> {
        Ok(self.conversations.clone())
    }

    fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, xbabel_core::ProviderError> {
        let from = |id: &str, name: &str| ChatLine {
            sender_name: Some(name.into()),
            ..ChatLine::plain(id, "hi")
        };
        let mut own = ChatLine::plain("m4", "hello");
        own.from_self = true;
        own.sender_name = Some("Me".into());
        Ok(vec![
            from("m1", "Ada Lovelace"),
            from("m2", "Ben Ito"),
            from("m3", "Ada Lovelace"),
            own,
        ])
    }

    fn send_text(&mut self, _: &str, _: &str) -> Result<(), xbabel_core::ProviderError> {
        Ok(())
    }

    fn mark_read(&mut self, _: &str) -> Result<(), xbabel_core::ProviderError> {
        Ok(())
    }
}

#[test]
fn a_nameless_conversation_shows_its_participant_names() {
    let (mut hub, work) = work_hub();
    hub.attach_chat_provider(Box::new(SpokenGroup {
        account_id: work.clone(),
        conversations: vec![nameless_group(&work, "19:spoken")],
    }));
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Groups);
    hub.open_conversation("19:spoken").expect("open");
    assert_eq!(hub.group_list_rows()[0].title, "Ada Lovelace, Ben Ito");
}
