//! The mark on a blocked or possibly harmful message in the stream (hub-upstream-ui-ports 34).

use super::stream_scroll::Stream;
use super::stream_time::open_group;
use super::*;
use gpui::TestAppContext;
use xbabel_core::{InterfaceLanguage, MessagePart, PolicyMark, PolicyRule};

const BLOCKED: PolicyMark = PolicyMark {
    rule: PolicyRule::Organization,
    blocked: true,
};
const PHISHING: PolicyMark = PolicyMark {
    rule: PolicyRule::Phishing,
    blocked: false,
};

fn marked(id: &str, body: &str, mark: PolicyMark) -> ChatLine {
    let mut line = ChatLine::plain(id, body);
    line.parts = vec![MessagePart::Policy(mark)];
    line
}

#[test]
fn the_mark_stands_on_the_message_in_the_stream() {
    let mut app = TestAppContext::single();
    let lines = vec![
        ChatLine::plain("1", "hi"),
        marked("2", "", BLOCKED),
        marked("3", "click", PHISHING),
    ];
    let stream = Stream::on(&mut app, open_group(lines));
    assert_eq!(stream.window.debug_bounds("policy-mark-1"), None);
    for (mark, message) in [
        ("policy-mark-2", "stream-message-2"),
        ("policy-mark-3", "stream-message-3"),
    ] {
        let mark = stream.window.debug_bounds(mark).expect("mark");
        let message = stream.window.debug_bounds(message).expect("message");
        assert!(message.contains(&mark.center()));
    }
}

#[test]
fn the_mark_says_why_in_both_languages() {
    let mut hub = open_group(Vec::new());
    hub.interface_language = InterfaceLanguage::German;
    assert_eq!(
        hub.policy_mark_text(BLOCKED, false),
        "Blockiert: Eine Regel der Organisation lässt diese Nachricht nicht zu."
    );
    assert!(hub.policy_mark_text(BLOCKED, true).contains("Nur du"));
    hub.interface_language = InterfaceLanguage::English;
    assert_eq!(
        hub.policy_mark_text(PHISHING, false),
        "Careful: this message could be a phishing attempt."
    );
}
