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
    assert_eq!(icon_of(HubSection::Groups), Some(LucideIcon::MessagesSquare));
    assert_eq!(icon_of(HubSection::Personen), Some(LucideIcon::Users));
}
