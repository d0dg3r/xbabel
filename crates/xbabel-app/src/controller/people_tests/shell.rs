//! `ui_people.rs` draws the **Personen** view data the Hub hands it.

const PEOPLE: &str = include_str!("../../ui_people.rs");

#[test]
fn personen_shell_opens_the_new_entry_hint_or_form_from_the_hub() {
    assert!(PEOPLE.contains("self.hub.personen_new_entry()"));
    assert!(PEOPLE.contains("this.hub.open_personen_address_book_settings()"));
}

#[test]
fn personen_shell_shows_a_directory_hit_mail_instead_of_the_account_label() {
    assert!(PEOPLE.contains("self.hub.personen_directory_secondary(&directory_person)"));
    assert!(!PEOPLE.contains("secondary: Some(account_label"));
}

#[test]
fn personen_shell_keeps_the_directory_heading_in_sentence_case() {
    assert!(!PEOPLE.contains("directory_heading.to_uppercase()"));
}

#[test]
fn person_detail_shell_draws_icon_actions_and_mail_phone_rows() {
    assert!(PEOPLE.contains("self.hub.person_detail_actions()"));
    assert!(PEOPLE.contains("self.hub.person_detail_rows()"));
}

#[test]
fn person_detail_shell_heads_with_the_name_not_the_type_prefixed_mail_heading() {
    assert!(PEOPLE.contains(".person_detail_heading()"));
    assert!(!PEOPLE.contains("person_sheet_heading"));
}

#[test]
fn person_detail_shell_marks_each_reach_out_button_with_its_provider() {
    assert!(PEOPLE.contains("Some(action.provider)"));
}

#[test]
fn person_detail_shell_draws_source_cards_with_styled_buttons() {
    assert!(PEOPLE.contains("self.hub.person_detail_sources()"));
    assert!(PEOPLE.contains("self.obsidian_text_button("));
    assert!(!PEOPLE.contains("\"person-reconcile\",\n                self.hub.personen_reconcile_label(),\n                surface::ShellAction"));
}
