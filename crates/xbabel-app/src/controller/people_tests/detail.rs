//! **Person** detail: reach-out icon buttons and mail / phone rows.

use super::*;
use crate::controller::person_detail_view::{PersonDetailAction, PersonDetailRow};
use crate::surface::LucideIcon;

#[test]
fn person_detail_offers_each_reach_out_path_as_an_icon_button_with_a_tooltip() {
    let (mut hub, person_id) = ada_with_org_conversation();
    hub.open_personen();
    hub.choose_personen_row(&person_id, 1_700_000_200);
    assert!(
        hub.person_detail_actions().contains(&PersonDetailAction {
            icon: LucideIcon::MessageSquare,
            tooltip: "Chat · Arbeit".into(),
            path_index: 0,
        }),
        "{:?}",
        hub.person_detail_actions()
    );
}

#[test]
fn person_detail_lists_mail_then_phone_as_rows() {
    let mut hub = boot_hub();
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41791111111".into()],
            image: None,
            context: ContextKind::Work,
        }]);
    let person_id = hub.personen_list()[0].person_id.clone();
    hub.choose_personen_row(&person_id, 1_700_000_200);
    assert_eq!(
        hub.person_detail_rows(),
        vec![
            PersonDetailRow {
                icon: LucideIcon::Mail,
                value: "ada@work.example".into(),
            },
            PersonDetailRow {
                icon: LucideIcon::Phone,
                value: "+41791111111".into(),
            },
        ]
    );
}
