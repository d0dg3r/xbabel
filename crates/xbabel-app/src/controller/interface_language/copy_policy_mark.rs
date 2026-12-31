//! What stands on a message a rule blocked or warns about.

use xbabel_core::{PolicyMark, PolicyRule};

use super::*;

impl HubController {
    /// The sentence for `mark`. `own` is a message of the signed-in user, who still reads it.
    pub(crate) fn policy_mark_text(&self, mark: PolicyMark, own: bool) -> &'static str {
        let (german, english) = match (mark.rule, mark.blocked, own) {
            (PolicyRule::HarmfulContent, ..) => (
                "Blockiert, weil der Inhalt schädlich sein könnte.",
                "Blocked because the content might be harmful.",
            ),
            (PolicyRule::FileType, ..) => (
                "Blockiert, weil die Nachricht einen nicht erlaubten Dateityp enthält.",
                "Blocked because the message has a file type that is not allowed.",
            ),
            (PolicyRule::HarmfulLink, ..) => (
                "Achtung: Diese Nachricht enthält einen Link, der schädlich sein könnte.",
                "Careful: this message has a link that might be harmful.",
            ),
            (PolicyRule::Phishing, ..) => (
                "Achtung: Diese Nachricht könnte ein Phishing-Versuch sein.",
                "Careful: this message could be a phishing attempt.",
            ),
            (PolicyRule::Organization, true, true) => (
                "Blockiert: Eine Regel der Organisation lässt diese Nachricht nicht zu. Nur du siehst sie.",
                "Blocked: a rule of the organisation does not allow this message. Only you see it.",
            ),
            (PolicyRule::Organization, true, false) => (
                "Blockiert: Eine Regel der Organisation lässt diese Nachricht nicht zu.",
                "Blocked: a rule of the organisation does not allow this message.",
            ),
            (PolicyRule::Organization, false, _) => (
                "Eine Regel der Organisation hat diese Nachricht gekennzeichnet.",
                "A rule of the organisation flagged this message.",
            ),
        };
        match self.interface_language {
            InterfaceLanguage::German => german,
            InterfaceLanguage::English => english,
        }
    }
}
