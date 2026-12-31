//! The fixture chat **Provider** of the dev fixtures: one Teams Org **Account**, a few
//! **Conversation**s, and the Direct **Conversation** with Anna Example with about eight
//! messages from this morning. All content stays in memory; nothing is sent.

use xbabel_core::{
    AccountId, ChatLine, ChatProvider, ContextKind, ConversationKind, ConversationSummary,
    MessagePart, ProviderError, SessionHealth,
};

use super::super::InterfaceLanguage;

/// The id of Anna's Direct **Conversation**; `chat-open` opens it.
pub(super) const ANNA_CONVERSATION_ID: &str = "dev-fixture:direct:anna-example";
pub(super) const ANNA_ID: &str = "dev-fixture:person:anna-example";
pub(super) const ANNA_NAME: &str = "Anna Example";
pub(super) const ANNA_EMAIL: &str = "anna@example.com";
const BEN_CONVERSATION_ID: &str = "dev-fixture:direct:ben-sample";
const KICKOFF_URL: &str = "https://example.com/northern-lights/kickoff";

/// Chat **Provider** of the dev fixtures. Texts follow the **InterfaceLanguage** it was
/// built with; the latest message time comes from the **Hub**'s clock.
pub(super) struct FixtureChat {
    account_id: AccountId,
    context: ContextKind,
    language: InterfaceLanguage,
    latest_epoch_secs: i64,
    cards: bool,
}

impl FixtureChat {
    pub(super) fn new(
        account_id: AccountId,
        context: ContextKind,
        language: InterfaceLanguage,
        latest_epoch_secs: i64,
        cards: bool,
    ) -> Self {
        Self {
            account_id,
            context,
            language,
            latest_epoch_secs,
            cards,
        }
    }

    fn summary(&self, id: &str, title: &str, email: &str, latest: &str) -> ConversationSummary {
        ConversationSummary {
            id: id.into(),
            account_id: self.account_id.clone(),
            context: self.context,
            kind: ConversationKind::Direct,
            title: title.into(),
            unread_count: 0,
            latest_line: latest.into(),
            latest_from_self: false,
            presence: None,
            direct_participant_email: Some(email.into()),
            direct_participant_id: None,
        }
    }

    fn copy(&self) -> &'static FixtureCopy {
        match self.language {
            InterfaceLanguage::German => &GERMAN,
            InterfaceLanguage::English => &ENGLISH,
        }
    }
}

/// The fixture texts in one **InterfaceLanguage**.
struct FixtureCopy {
    ben_latest: &'static str,
    greeting: &'static str,
    room: &'static str,
    kickoff: &'static str,
    kickoff_title: &'static str,
    import_question: &'static str,
    quoted_reply: &'static str,
    before_lunch: &'static str,
    ben_joins: &'static str,
    see_you: &'static str,
}

const ENGLISH: FixtureCopy = FixtureCopy {
    ben_latest: "Can you share the budget sheet?",
    greeting: "Good morning! Are we still on for the Northern Lights review at ten?",
    room: "Yes, I booked the small meeting room.",
    kickoff: "Here is the kickoff summary:",
    kickoff_title: "Project Northern Lights: kickoff summary",
    import_question: "One question about the import job. It failed on empty rows, so I added this:",
    quoted_reply: "> It failed on empty rows, so I added this:\nLooks good. Please add a test for it too.",
    before_lunch: "Will do before lunch.",
    ben_joins: "Ben Sample joins the review as well.",
    see_you: "Perfect, see you at ten.",
};

const GERMAN: FixtureCopy = FixtureCopy {
    ben_latest: "Kannst du die Budgettabelle teilen?",
    greeting: "Guten Morgen! Bleibt es bei der Nordlicht-Besprechung um zehn?",
    room: "Ja, ich habe den kleinen Sitzungsraum gebucht.",
    kickoff: "Hier die Zusammenfassung vom Kickoff:",
    kickoff_title: "Projekt Nordlicht: Zusammenfassung vom Kickoff",
    import_question: "Eine Frage zum Import: Er ist an leeren Zeilen gescheitert, darum habe ich das ergänzt:",
    quoted_reply: "> Er ist an leeren Zeilen gescheitert, darum habe ich das ergänzt:\nSieht gut aus. Bitte noch einen Test dazu.",
    before_lunch: "Mache ich vor dem Mittag.",
    ben_joins: "Ben Sample ist bei der Besprechung auch dabei.",
    see_you: "Perfekt, bis um zehn.",
};

const IMPORT_FIX: &str =
    "for row in rows {\n    if row.is_empty() {\n        continue;\n    }\n    import(row)?;\n}";

fn line(id: &str, body: &str, from_self: bool) -> ChatLine {
    ChatLine {
        root_id: None,
        links: Vec::new(),
        id: id.into(),
        body: body.into(),
        parts: Vec::new(),
        edited: false,
        edit_locked: false,
        own_text: None,
        delete_locked: false,
        deleted: false,
        from_self,
        sender_id: (!from_self).then(|| ANNA_ID.into()),
        sender_name: (!from_self).then(|| ANNA_NAME.into()),
        sent_epoch_secs: None,
    }
}

/// Sixty messages, each with a card of a build report and a **CodeBlock**.
fn card_lines() -> Vec<ChatLine> {
    let facts: Vec<_> = (1..=8)
        .map(|step| serde_json::json!({ "title": format!("Step {step}"), "value": "passed" }))
        .collect();
    (0..60)
        .map(|at| {
            let mut report = line(&format!("card-{at}"), "Build report", false);
            let card = serde_json::json!({
                "type": "AdaptiveCard",
                "body": [
                    { "type": "TextBlock", "text": format!("Nightly build {at}") },
                    { "type": "FactSet", "facts": facts },
                    { "type": "ColumnSet", "columns": [{ "items": [
                        { "type": "TextBlock", "text": "All targets are green." }
                    ] }] }
                ]
            });
            report.parts.push(MessagePart::AdaptiveCard {
                content_json: card.to_string(),
                card_id: format!("report-{at}"),
            });
            report.parts.push(MessagePart::CodeBlock {
                source: IMPORT_FIX.repeat(3),
                language: Some("rust".into()),
            });
            report
        })
        .collect()
}

impl ChatProvider for FixtureChat {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        SessionHealth::Connected
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        let copy = self.copy();
        Ok(vec![
            self.summary(ANNA_CONVERSATION_ID, ANNA_NAME, ANNA_EMAIL, copy.see_you),
            self.summary(
                BEN_CONVERSATION_ID,
                "Ben Sample",
                "ben@example.com",
                copy.ben_latest,
            ),
        ])
    }

    fn latest_message_epoch_secs(&self, conversation_id: &str) -> Option<i64> {
        match conversation_id {
            ANNA_CONVERSATION_ID => Some(self.latest_epoch_secs),
            BEN_CONVERSATION_ID => Some(self.latest_epoch_secs - 40 * 60),
            _ => None,
        }
    }

    fn latest_messages(&self, conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        if conversation_id != ANNA_CONVERSATION_ID {
            return Ok(Vec::new());
        }
        if self.cards {
            return Ok(card_lines());
        }
        let copy = self.copy();
        let mut import = line("m4", copy.import_question, true);
        import.parts.push(MessagePart::CodeBlock {
            source: IMPORT_FIX.into(),
            language: Some("rust".into()),
        });
        let mut lunch = line("m6", copy.before_lunch, true);
        lunch.parts.push(MessagePart::Reaction {
            key: "like".into(),
            user_id: Some(ANNA_ID.into()),
        });
        Ok(vec![
            line("m1", copy.greeting, false),
            line("m2", copy.room, true),
            line("m3", &format!("{}\n{KICKOFF_URL}", copy.kickoff), false),
            import,
            line("m5", copy.quoted_reply, false),
            lunch,
            line("m7", copy.ben_joins, false),
            line("m8", copy.see_you, true),
        ])
    }

    /// The link of the fixture has a preview title; any other link has none.
    fn preview_link(&self, url: &str) -> Result<String, ProviderError> {
        if url == KICKOFF_URL {
            Ok(self.copy().kickoff_title.into())
        } else {
            Err(ProviderError::unsupported("preview_link"))
        }
    }

    /// The fixture sends nothing: a visible error, not a silent success.
    fn send_text(&mut self, _conversation_id: &str, _text: &str) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("send_text"))
    }

    /// Every fixture **Conversation** is already read.
    fn mark_read(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Ok(())
    }
}
