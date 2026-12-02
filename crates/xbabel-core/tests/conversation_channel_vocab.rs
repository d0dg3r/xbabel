//! Glossary: TypingHint / ReadReceipt / ScheduledMessage name Conversation or Channel ids,
//! not the `_Avoid_` synonym «thread».

use xbabel_core::{AccountId, ReadReceipt, ScheduledMessage, TypingHint};

#[test]
fn typing_hint_names_conversation_or_channel_id() {
    let hint = TypingHint {
        conversation_or_channel_id: "19:ada_me@unq.gbl.spaces".into(),
        participant_id: "ada".into(),
        display_name: "Ada".into(),
    };
    assert_eq!(hint.conversation_or_channel_id, "19:ada_me@unq.gbl.spaces");
}

#[test]
fn read_receipt_names_conversation_or_channel_id() {
    let receipt = ReadReceipt {
        conversation_or_channel_id: "19:channel-general@thread.tacv2".into(),
        message_id: "1000".into(),
        reader_id: "bea".into(),
    };
    assert_eq!(
        receipt.conversation_or_channel_id,
        "19:channel-general@thread.tacv2"
    );
}

#[test]
fn scheduled_message_names_conversation_or_channel_id() {
    let scheduled = ScheduledMessage {
        id: "sched-1".into(),
        account_id: AccountId("teams-org".into()),
        conversation_or_channel_id: "19:ada_me@unq.gbl.spaces".into(),
        body: "later".into(),
        send_at_epoch_secs: 1_700_000_000,
    };
    assert_eq!(
        scheduled.conversation_or_channel_id,
        "19:ada_me@unq.gbl.spaces"
    );
}
