//! **Person** detail: reach-out icon buttons and mail / phone rows.

use super::*;
use crate::controller::people::person_detail_view::{
    PersonDetailAction, PersonDetailRow, PersonDetailSource,
};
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
            provider: crate::surface::provider_micro_icon(&ProviderKind::TeamsOrg),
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

#[test]
fn person_detail_phone_row_shows_the_number_as_the_address_book_stores_it() {
    let mut hub = boot_hub();
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41 79 111 11 11".into()],
            image: None,
            context: ContextKind::Work,
        }]);
    let person_id = hub.personen_list()[0].person_id.clone();
    hub.choose_personen_row(&person_id, 1_700_000_200);
    assert_eq!(
        hub.person_detail_rows()[1],
        PersonDetailRow {
            icon: LucideIcon::Phone,
            value: "+41 79 111 11 11".into(),
        }
    );
}

#[test]
fn person_detail_header_is_the_name_without_a_type_prefix_or_the_mail_row_again() {
    let mut hub = boot_hub();
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Work,
        }]);
    let person_id = hub.personen_list()[0].person_id.clone();
    hub.choose_personen_row(&person_id, 1_700_000_200);
    assert_eq!(hub.person_detail_heading().as_deref(), Some("Ada"));
}

#[test]
fn person_detail_sip_call_carries_the_sip_provider_mark_so_it_differs_from_a_teams_call() {
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("sip-work".into()),
            display_name: "Nebenstelle".into(),
            provider: ProviderKind::Sip,
            context: ContextKind::Work,
        }],
        sip_endpoints: vec![xbabel_core::SipEndpointConfig {
            id: "ep-1".into(),
            account_id: AccountId("sip-work".into()),
            context: ContextKind::Work,
            name: "Desk".into(),
            enabled: true,
            registrar: "sip:pbx.example".into(),
            username: "100".into(),
            transport: xbabel_core::SipTransport::Udp,
            stun_url: None,
        }],
        ..HubConfig::default()
    };
    let store = xbabel_store::SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Cam".into(),
            emails: Vec::new(),
            phones: vec!["+41791234567".into()],
            image: None,
            context: ContextKind::Work,
        }]);
    hub.set_context_filter(ContextFilter::Work);
    hub.open_personen();
    let person_id = hub.personen_list()[0].person_id.clone();
    hub.choose_personen_row(&person_id, 1_700_000_200);
    assert_eq!(
        hub.person_detail_actions()[0].provider,
        crate::surface::provider_micro_icon(&ProviderKind::Sip)
    );
}

/// Ada on «Kontakte Arbeit»; «Kontakte privat» is switched on but does not hold her.
fn ada_on_one_of_two_address_books(work_entry_name: &str) -> HubController {
    use xbabel_core::{AddressBookSourceConfig, AddressBookSourceKind};
    let book = |id: &str, name: &str, context: ContextKind| AddressBookSourceConfig {
        id: id.into(),
        account_id: AccountId("dav".into()),
        kind: AddressBookSourceKind::CardDav,
        context,
        name: name.into(),
        enabled: true,
        url: String::new(),
        username: None,
    };
    let config = HubConfig {
        address_book_sources: vec![
            book("work-book", "Kontakte Arbeit", ContextKind::Work),
            book("home-book", "Kontakte privat", ContextKind::Personal),
        ],
        ..HubConfig::default()
    };
    let store = xbabel_store::SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.person_mail_index_mut()
        .ingest_address_book(vec![AddressBookEntry {
            source_id: "work-book".into(),
            display_name: work_entry_name.into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41 79 111 11 11".into()],
            image: None,
            context: ContextKind::Work,
        }]);
    let person_id = hub.personen_list()[0].person_id.clone();
    hub.choose_personen_row(&person_id, 1_700_000_200);
    hub
}

#[test]
fn person_detail_source_card_names_the_address_book_without_repeating_name_mail_or_phone() {
    let hub = ada_on_one_of_two_address_books("Ada");
    assert_eq!(
        hub.person_detail_sources()[0],
        PersonDetailSource {
            source_id: "work-book".into(),
            name: "Kontakte Arbeit".into(),
            holds_person: true,
            note: None,
        }
    );
}

#[test]
fn person_detail_offers_a_switched_on_address_book_without_the_person_as_a_card_to_add_to() {
    let hub = ada_on_one_of_two_address_books("Ada");
    assert_eq!(
        hub.person_detail_sources()[1],
        PersonDetailSource {
            source_id: "home-book".into(),
            name: "Kontakte privat".into(),
            holds_person: false,
            note: None,
        }
    );
}

#[test]
fn person_detail_source_card_shows_its_own_fields_when_the_books_disagree() {
    let mut hub = ada_on_one_of_two_address_books("Ada");
    hub.person_mail_index_mut().ingest_address_book(vec![
        AddressBookEntry {
            source_id: "work-book".into(),
            display_name: "Ada".into(),
            emails: vec!["ada@work.example".into()],
            phones: vec!["+41 79 111 11 11".into()],
            image: None,
            context: ContextKind::Work,
        },
        AddressBookEntry {
            source_id: "home-book".into(),
            display_name: "Ada L.".into(),
            emails: vec!["ada@work.example".into()],
            phones: Vec::new(),
            image: None,
            context: ContextKind::Personal,
        },
    ]);
    assert_eq!(
        hub.person_detail_sources()[0].note.as_deref(),
        Some("Ada L. · ada@work.example"),
        "{:?}",
        hub.person_detail_sources()
    );
}

#[test]
fn english_person_detail_titles_the_source_cards_address_books() {
    let mut hub = boot_hub();
    hub.resolve_interface_language("en");
    assert_eq!(hub.person_detail_sources_heading(), "Address books");
}
