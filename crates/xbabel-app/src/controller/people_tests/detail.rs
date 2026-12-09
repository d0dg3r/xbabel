//! **Person** detail: reach-out icon buttons and mail / phone rows.

use super::*;
use crate::controller::person_detail_view::PersonDetailAction;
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
