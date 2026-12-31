//! What a screen reader hears of the **Conversation** list: the sentence of a row, and the
//! drawn list with its roles, names, places and states.

use super::*;
use crate::spoken::heard::{Heard, heard, named, press};
use crate::ui_settings::connect_form_tests::shell;
use gpui::{Role, TestAppContext};
use xbabel_core::{
    ChatLine, ChatProvider, ConversationKind, ConversationSummary, MessagePart, PresenceStatus,
    ProviderError, SessionHealth,
};

struct Listed(AccountId, std::cell::RefCell<Option<String>>);

fn row(id: &str, kind: ConversationKind, title: &str) -> ConversationSummary {
    ConversationSummary {
        id: id.into(),
        account_id: AccountId("one".into()),
        context: ContextKind::Work,
        kind,
        title: title.into(),
        unread_count: 0,
        latest_line: "see you\nthen".into(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    }
}

impl ChatProvider for Listed {
    fn account_id(&self) -> &AccountId {
        &self.0
    }
    fn session_health(&self) -> SessionHealth {
        SessionHealth::Connected
    }
    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        Ok(vec![
            ConversationSummary {
                unread_count: 2,
                presence: Some(PresenceStatus::Busy),
                ..row("ada", ConversationKind::Direct, "Ada")
            },
            row("grace", ConversationKind::Direct, "Grace"),
        ])
    }
    fn has_conversation_list(&self) -> bool {
        true
    }
    fn begin_background_latest_messages(&self, id: &str) -> bool {
        *self.1.borrow_mut() = Some(id.into());
        true
    }
    fn take_background_latest_messages(
        &self,
    ) -> Option<(String, Result<Vec<ChatLine>, ProviderError>)> {
        let id = self.1.borrow_mut().take()?;
        let lines = self.latest_messages(&id);
        Some((id, lines))
    }
    fn latest_messages(&self, _: &str) -> Result<Vec<ChatLine>, ProviderError> {
        let from = |id, body| {
            ChatLine::plain(id, body)
                .with_sender(Some("8:ada".to_string()), Some("Ada".to_string()))
        };
        let reaction = |user: &str| MessagePart::Reaction {
            key: "like".into(),
            user_id: Some(user.into()),
        };
        Ok(vec![
            from("1000", "hi"),
            ChatLine {
                edited: true,
                parts: vec![
                    MessagePart::File {
                        name: "plan.pdf".into(),
                        url: "https://example.org/plan.pdf".into(),
                    },
                    MessagePart::Voice {
                        url: "https://example.org/voice".into(),
                        seconds: 12,
                    },
                    reaction("8:grace"),
                    reaction("8:me"),
                ],
                ..from("1001", "look")
            },
            ChatLine {
                from_self: true,
                sender_id: Some("8:me".into()),
                ..from("1002", "yes")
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

fn hub(language: InterfaceLanguage) -> HubController {
    let config = HubConfig {
        accounts: vec![AccountConfig {
            id: AccountId("one".into()),
            display_name: "Work".into(),
            provider: ProviderKind::TeamsOrg,
            context: ContextKind::Work,
        }],
        ..HubConfig::default()
    };
    let store = SqliteHubStore::open_in_memory().expect("store");
    let mut hub = HubController::boot(config, Box::new(store)).expect("boot");
    hub.set_interface_language(language).expect("language");
    hub.attach_chat_provider(Box::new(Listed(
        AccountId("one".into()),
        Default::default(),
    )));
    hub.refresh_live_inbox();
    hub.set_section(HubSection::Chats);
    hub
}

fn ada(hub: &HubController) -> String {
    let rows = hub.chat_list_rows();
    let row = rows.iter().find(|row| row.title == "Ada").expect("ada");
    hub.chat_row_spoken(row)
}

#[test]
fn a_row_says_name_unread_presence_and_latest_line_in_both_languages() {
    assert_eq!(
        ada(&hub(InterfaceLanguage::German)),
        "Ada, 2 ungelesen, Beschäftigt, see you then, Work"
    );
    assert_eq!(
        ada(&hub(InterfaceLanguage::English)),
        "Ada, 2 unread, Busy, see you then, Work"
    );
}

#[test]
fn a_read_row_says_nothing_about_unread() {
    let hub = hub(InterfaceLanguage::English);
    let rows = hub.chat_list_rows();
    let grace = rows.iter().find(|row| row.title == "Grace").expect("grace");
    assert_eq!(hub.chat_row_spoken(grace), "Grace, see you then, Work");
}

#[test]
fn a_channel_row_says_name_unread_and_latest_line() {
    let hub = hub(InterfaceLanguage::German);
    let row = crate::controller::chats::ChannelListRow {
        channel_id: "19:a@thread.tacv2".into(),
        account_id: AccountId("one".into()),
        title: "Plan".into(),
        provider_micro_icon: crate::surface::provider_micro_icon(&ProviderKind::TeamsOrg),
        time: "09:12".into(),
        image: None,
        latest_line: "done".into(),
        unread_count: 1,
        selected: false,
    };
    assert_eq!(
        hub.channel_row_spoken(&row),
        "Plan, 1 ungelesen, done, 09:12"
    );
}

#[gpui::test]
fn the_drawn_list_has_a_name_and_its_rows_open(app: &mut TestAppContext) {
    let (view, window) = shell(app, hub(InterfaceLanguage::English));
    assert_eq!(named(window, "Chats", Role::List).len(), 1);
    let rows = |window: &mut _| -> Vec<Heard> {
        heard(window)
            .into_iter()
            .filter(|control| control.role == Role::ListItem)
            .collect()
    };
    let drawn = rows(window);
    assert_eq!(drawn.len(), 2);
    assert!(drawn.iter().all(|row| row.selected == Some(false)));

    press(window, "Grace, see you then, Work");
    view.read_with(window, |view, _| {
        assert_eq!(view.hub.selected_conversation_id(), Some("grace"));
    });
    let open: Vec<_> = rows(window)
        .into_iter()
        .filter(|row| row.selected == Some(true))
        .map(|row| row.name)
        .collect();
    assert_eq!(open, ["Grace, see you then, Work"]);
}

#[gpui::test]
fn every_control_of_the_list_column_has_a_name(app: &mut TestAppContext) {
    let (_view, window) = shell(app, hub(InterfaceLanguage::English));
    let controls = heard(window);
    assert!(controls.iter().all(|control| !control.name.is_empty()));
    for tab in ["All, ", "Unread, ", "@Mentioned, "] {
        assert!(
            controls
                .iter()
                .any(|c| c.role == Role::Tab && c.name.starts_with(tab)),
            "{tab}: {controls:?}"
        );
    }
}

fn open_ada(hub: &mut HubController) {
    hub.open_account_conversation(&AccountId("one".into()), "ada")
        .expect("open");
    hub.settle_open_history();
}

fn message(hub: &mut HubController, id: &str) -> String {
    open_ada(hub);
    let stream = hub.prepared_stream().expect("stream");
    let message = stream
        .messages
        .iter()
        .find(|m| m.id == id)
        .expect("message");
    hub.message_spoken(message)
}

#[test]
fn a_grouped_message_says_its_author_and_everything_it_carries() {
    assert_eq!(
        message(&mut hub(InterfaceLanguage::German), "1001"),
        "Ada: look, Datei plan.pdf, Sprachnachricht 12 Sekunden, Reaktion 👍 2, bearbeitet"
    );
    assert_eq!(
        message(&mut hub(InterfaceLanguage::English), "1001"),
        "Ada: look, File plan.pdf, Voice message 12 seconds, Reaction 👍 2, edited"
    );
}

#[test]
fn a_deleted_message_says_only_that() {
    let mut hub = hub(InterfaceLanguage::English);
    open_ada(&mut hub);
    let mut deleted = hub.prepared_stream().expect("stream").messages[0].clone();
    deleted.deleted = true;
    assert_eq!(hub.message_spoken(&deleted), "Ada: deleted");
}

#[test]
fn a_reaction_is_known_as_set_only_by_the_user_themself() {
    let mut hub = hub(InterfaceLanguage::English);
    open_ada(&mut hub);
    assert_eq!(hub.open_reaction_is_set("1001", "like"), Some(true));
    assert_eq!(hub.open_reaction_is_set("1000", "like"), Some(false));
}

#[gpui::test]
fn the_stream_is_a_list_of_messages_and_the_composer_has_a_name(app: &mut TestAppContext) {
    let mut hub = hub(InterfaceLanguage::English);
    open_ada(&mut hub);
    let (_view, window) = shell(app, hub);
    assert_eq!(named(window, "Messages in Ada", Role::List).len(), 1);
    let said = heard(window);
    let has = |role: Role, name: &str| said.iter().any(|c| c.role == role && c.name == name);
    assert!(has(Role::ListItem, "Ada: hi"), "{said:#?}");
    assert!(has(Role::Group, "File plan.pdf"));
    assert!(has(Role::Slider, "Position in the voice message"));
    assert!(has(Role::Button, "Send"));
    assert!(has(Role::Button, "Insert code"));
    assert!(
        said.iter().any(|control| control.name == "Message to Ada"),
        "{said:#?}"
    );
}

#[test]
fn a_tile_says_who_it_is_and_its_marks() {
    let hub = hub(InterfaceLanguage::English);
    let tile = crate::controller::CallRemoteTile {
        participant_id: "1".into(),
        display_name: "Grace".into(),
        origin_mark: Some("External"),
        image: None,
        video_key: xbabel_core::VideoKey::Participant("1".into()),
        has_video: false,
        muted: Some(true),
        dominant_speaker: false,
        reaction: Some(xbabel_core::CallReaction::RaisedHand),
    };
    assert_eq!(
        hub.call_tile_spoken(&tile),
        "Grace, External, muted, hand raised"
    );
}

#[gpui::test]
fn the_dock_of_a_call_says_what_is_on(app: &mut TestAppContext) {
    let (mut hub, _) = crate::controller::call_cockpit::tests::hub_with_active_org_call();
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("language");
    hub.set_section(HubSection::Calls);
    let microphone = hub.call_mute_toggle_label().to_string();
    let hang_up = hub.calls_hangup_label().to_string();
    let (_view, window) = shell(app, hub);
    let said = heard(window);
    let on: Vec<_> = said
        .iter()
        .filter(|control| control.name == microphone && control.role == Role::Button)
        .map(|control| control.on)
        .collect();
    assert!(on.contains(&Some(true)), "{said:#?}");
    assert!(said.iter().any(|control| control.name == hang_up));
}

/// The rule of the spec on every surface: what has a role has a name.
#[gpui::test]
fn no_area_of_the_hub_draws_a_control_without_a_name(app: &mut TestAppContext) {
    let (view, window) = shell(app, hub(InterfaceLanguage::English));
    for section in [
        HubSection::Today,
        HubSection::Calendar,
        HubSection::Chats,
        HubSection::Groups,
        HubSection::Channels,
        HubSection::Personen,
        HubSection::Calls,
        HubSection::Drafts,
        HubSection::Settings,
    ] {
        view.update(window, |view, cx| {
            view.hub.set_section(section);
            cx.notify();
        });
        let nameless: Vec<Heard> = heard(window)
            .into_iter()
            .filter(|control| control.name.is_empty() && spoken_role(control.role))
            .collect();
        assert!(nameless.is_empty(), "{section:?}: {nameless:#?}");
    }
}

/// Roles somebody presses, types into or picks.
fn spoken_role(role: Role) -> bool {
    matches!(
        role,
        Role::Button
            | Role::Link
            | Role::ListItem
            | Role::MenuItem
            | Role::Switch
            | Role::CheckBox
            | Role::Tab
            | Role::Slider
            | Role::TextInput
            | Role::MultilineTextInput
    )
}

#[test]
fn an_event_says_title_day_time_and_whether_it_can_be_joined() {
    let hub = hub(InterfaceLanguage::English);
    let day = chrono::NaiveDate::from_ymd_opt(2027, 1, 4).expect("day");
    assert_eq!(hub.day_spoken(day), "Monday, 4 January");
    let start = day.and_hms_opt(9, 0, 0).expect("time");
    let start = start
        .and_local_timezone(hub.hub_tz())
        .single()
        .expect("local")
        .timestamp();
    let mut event = UnifiedEvent {
        title: "Plan".into(),
        start_epoch_secs: start,
        end_epoch_secs: start + 1800,
        ..UnifiedEvent::default()
    };
    assert_eq!(
        hub.event_spoken(&event),
        "Plan, Monday, 4 January, 09:00 to 09:30"
    );
    event.all_day_date = Some("2027-01-04".into());
    assert!(
        hub.event_spoken(&event)
            .starts_with("Plan, Monday, 4 January, ")
    );
}

#[gpui::test]
fn an_incoming_call_says_who_calls_and_can_be_declined(app: &mut TestAppContext) {
    let (mut hub, account) = crate::controller::call_cockpit::tests::hub_with_active_org_call();
    hub.hangup_call(&account).expect("hang up");
    hub.set_interface_language(InterfaceLanguage::English)
        .expect("language");
    hub.set_section(HubSection::Chats);
    hub.receive_incoming_call_offer(
        &account,
        xbabel_core::IncomingCallOffer {
            ring_id: 22,
            caller: xbabel_core::Participant {
                id: "mia".into(),
                display_name: "Mia Keller".into(),
                email: None,
            },
            conversation_id: None,
            video: false,
            is_group: false,
            subject: None,
        },
        14,
    );
    let reject = hub.calls_reject_label().to_string();
    let (view, window) = shell(app, hub);
    let said = heard(window);
    assert!(
        said.iter()
            .any(|c| c.role == Role::Status && c.name.contains("Mia Keller")),
        "{said:#?}"
    );
    press(window, &reject);
    view.read_with(window, |view, _| {
        assert!(view.hub.incoming_call_banner().is_none());
    });
}
