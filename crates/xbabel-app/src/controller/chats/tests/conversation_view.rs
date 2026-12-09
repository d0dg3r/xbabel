use super::*;

fn hub_with_open_direct(account_name: &str, language: &str) -> HubController {
    let acct = AccountId("teams:org:1".into());
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: acct.clone(),
            display_name: account_name.into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.resolve_interface_language(language);
    hub.cached_conversations.push(ConversationSummary {
        id: "19:mara".into(),
        account_id: acct,
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: "Mara Vance".into(),
        unread_count: 0,
        latest_line: "ok".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    });
    hub.open_thread = Some(OpenThread {
        conversation_id: "19:mara".into(),
        lines: vec![
            ChatLine::plain("1", "Hallo"),
            ChatLine::plain("2", "Meine Antwort").with_from_self(true),
        ],
    });
    hub
}

#[test]
fn own_message_is_labelled_du_and_a_participant_keeps_the_name() {
    let hub = hub_with_open_direct("TH - Ich", "de");
    let stream = hub.prepared_stream().expect("open stream");
    assert_eq!(stream.messages[0].author_label, "Mara Vance");
    assert_eq!(stream.messages[1].author_label, "Du");
}

#[test]
fn own_message_is_labelled_you_in_an_english_hub() {
    let hub = hub_with_open_direct("TH - Ich", "en");
    let stream = hub.prepared_stream().expect("open stream");
    assert_eq!(stream.messages[1].author_label, "You");
}

#[test]
fn own_monogram_skips_dashes_digits_and_symbols() {
    let hub = hub_with_open_direct("TH - Ich", "de");
    let stream = hub.prepared_stream().expect("open stream");
    assert_eq!(stream.messages[1].initials, "TI");
}

#[test]
fn read_receipt_sentence_follows_the_interface_language() {
    assert_eq!(
        hub_with_open_direct("Joe", "de").chats_read_receipt(2),
        "2 gelesen"
    );
    assert_eq!(
        hub_with_open_direct("Joe", "en").chats_read_receipt(2),
        "2 read"
    );
}

#[test]
fn empty_view_names_the_section_while_nothing_is_selected() {
    let mut hub = hub_with_open_direct("Joe", "en");
    hub.open_thread = None;
    for (section, sentence) in [
        (HubSection::Chats, "Select a chat"),
        (HubSection::Groups, "Select a group"),
        (HubSection::Channels, "Select a channel"),
    ] {
        hub.set_section(section);
        assert_eq!(
            hub.conversation_empty_view().as_deref(),
            Some(sentence),
            "{section:?}"
        );
    }
    hub.resolve_interface_language("de");
    hub.set_section(HubSection::Channels);
    assert_eq!(
        hub.conversation_empty_view().as_deref(),
        Some("Wähle einen Kanal")
    );
}

#[test]
fn empty_view_is_none_once_a_conversation_is_open() {
    let mut hub = hub_with_open_direct("Joe", "en");
    hub.set_section(HubSection::Chats);
    hub.open_thread = Some(OpenThread {
        conversation_id: "19:mara".into(),
        lines: vec![ChatLine::plain("1", "Hallo")],
    });
    assert_eq!(hub.conversation_empty_view(), None);
}

#[test]
fn fold_control_reads_mehr_anzeigen_or_show_more() {
    assert_eq!(
        hub_with_open_direct("Joe", "de").chats_show_more_label(),
        "Mehr anzeigen"
    );
    assert_eq!(
        hub_with_open_direct("Joe", "en").chats_show_more_label(),
        "Show more"
    );
}

#[test]
fn typing_hint_names_the_participant_in_an_english_hub() {
    let hub = hub_with_open_direct("Joe", "en");
    assert_eq!(hub.chats_typing_hint("Mara Vance"), "Mara Vance is typing…");
}

#[test]
fn scheduled_count_says_scheduled_in_an_english_hub() {
    let hub = hub_with_open_direct("Joe", "en");
    assert_eq!(hub.chats_scheduled_count(2), "2 scheduled");
}

#[test]
fn adaptive_card_without_summary_reads_karte_in_a_german_hub() {
    assert_eq!(
        hub_with_open_direct("Joe", "de").chats_adaptive_card_fallback(),
        "Karte"
    );
}

#[test]
fn adaptive_card_without_summary_reads_card_in_an_english_hub() {
    assert_eq!(
        hub_with_open_direct("Joe", "en").chats_adaptive_card_fallback(),
        "Card"
    );
}
