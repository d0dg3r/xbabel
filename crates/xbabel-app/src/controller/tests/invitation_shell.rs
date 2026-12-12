//! The shell draws «Einladungen eintragen in» from the Hub and runs the **Invitation** scans
//! of a sync in the background (account-calendars 06); it draws and saves the SMTP host for the
//! replies (09). Source scans: whitespace is dropped first, so rustfmt line breaks do not
//! matter.

const ACCOUNTS: &str = include_str!("../../ui_settings/accounts.rs");
const INVITATION_CARD: &str = include_str!("../../ui_settings/invitation_calendar.rs");
const SYNC: &str = include_str!("../../ui_settings/mod.rs");
const MAIN: &str = include_str!("../../main.rs");
const FRAME: &str = include_str!("../../frame_probe.rs");

fn calls(source: &str, call: &str) -> bool {
    let compact: String = source.split_whitespace().collect();
    let call: String = call.split_whitespace().collect();
    compact.contains(&call)
}

#[test]
fn the_mail_account_card_draws_the_invitation_calendar_cards_of_the_hub() {
    assert!(calls(
        ACCOUNTS,
        "self.render_invitation_calendar_cards(&detail.account_id,"
    ));
    assert!(calls(
        INVITATION_CARD,
        "self.hub.settings_invitation_calendar_cards(account_id)"
    ));
}

#[test]
fn a_sync_runs_the_invitation_scans_beside_the_mail_fetch_and_hands_them_to_the_hub() {
    assert!(calls(
        SYNC,
        "let invitation_scans = start.invitation_scans;"
    ));
    assert!(calls(
        SYNC,
        "xbabel_mail::run_invitation_scans(&invitation_scans, &secrets, now_secs, None"
    ));
    assert!(calls(SYNC, "view.hub.apply_invitation_scans(invitations);"));
}

#[test]
fn choosing_a_calendar_on_the_card_saves_it_through_the_hub_and_syncs() {
    assert!(calls(INVITATION_CARD, "Some(source_id.clone()),"));
    assert!(calls(
        INVITATION_CARD,
        ".set_mail_invitation_calendar(mail_source_id, calendar_source_id)"
    ));
    assert!(calls(
        INVITATION_CARD,
        "Ok(()) if turned_on => self.trigger_sync(cx),"
    ));
}

#[test]
fn the_mail_account_card_draws_the_smtp_host_the_hub_hands_it() {
    assert!(calls(
        INVITATION_CARD,
        ".child(card.smtp_host_label.clone())"
    ));
    assert!(calls(
        INVITATION_CARD,
        "Input::new(&self.smtp_host_field.input)"
    ));
    assert!(calls(
        INVITATION_CARD,
        ".map(|card| (card.mail_source_id, card.smtp_host))"
    ));
    assert!(calls(INVITATION_CARD, "input.set_value(host, window, cx)"));
}

#[test]
fn the_smtp_host_typed_on_the_card_is_saved_through_the_hub() {
    assert!(calls(
        INVITATION_CARD,
        ".set_mail_smtp_host(&mail_source_id, &typed)"
    ));
}

#[test]
fn the_hub_window_holds_the_smtp_host_field_and_fills_it_before_a_frame() {
    assert!(calls(MAIN, "smtp_host_field: ui_settings::SmtpHostField,"));
    assert!(calls(MAIN, "&self.smtp_host_field.input,"));
    assert!(calls(FRAME, "self.schedule_smtp_host_sync(window, cx);"));
}
