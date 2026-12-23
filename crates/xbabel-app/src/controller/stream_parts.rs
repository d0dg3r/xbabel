//! What the open stream paints of a card and of a **CodeBlock**: read once per message.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use xbabel_core::{ChatLine, MessagePart};

use super::summarize_adaptive_card;
use crate::surface::{SurfaceColor, code_syntax_colours};

/// One part of a message as the stream paints it, at the place of its `MessagePart`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PreparedPart {
    /// The lines of a card; the first one is its heading.
    Card(Vec<Arc<str>>),
    /// The stand-in of a card without text.
    CardWithoutText(Arc<str>),
    /// The source of a **CodeBlock** and the colours of its byte ranges.
    Code {
        source: Arc<str>,
        colours: Vec<(Range<usize>, SurfaceColor)>,
    },
    /// Painted from the `MessagePart` itself.
    AsSent,
}

/// The prepared parts of the open **Conversation**'s messages.
#[derive(Default)]
pub(crate) struct PreparedParts(RefCell<Prepared>);

#[derive(Default)]
struct Prepared {
    conversation_id: String,
    /// By message id.
    messages: HashMap<String, Read>,
}

/// What was read of one message, and what it gave.
struct Read {
    parts: Vec<MessagePart>,
    stand_in: &'static str,
    prepared: Arc<[PreparedPart]>,
}

impl PreparedParts {
    /// The parts of `line`, read once for as long as they and `stand_in` stay. `stand_in` is the
    /// word for a card without text.
    pub(crate) fn of(
        &self,
        conversation_id: &str,
        line: &ChatLine,
        stand_in: &'static str,
    ) -> Arc<[PreparedPart]> {
        let mut held = self.0.borrow_mut();
        if held.conversation_id != conversation_id {
            held.conversation_id = conversation_id.to_string();
            held.messages.clear();
        }
        if let Some(read) = held.messages.get(&line.id)
            && read.stand_in == stand_in
            && read.parts == line.parts
        {
            return Arc::clone(&read.prepared);
        }
        let prepared: Arc<[PreparedPart]> = line
            .parts
            .iter()
            .map(|part| prepare(part, stand_in))
            .collect();
        held.messages.insert(
            line.id.clone(),
            Read {
                parts: line.parts.clone(),
                stand_in,
                prepared: Arc::clone(&prepared),
            },
        );
        prepared
    }
}

fn prepare(part: &MessagePart, stand_in: &str) -> PreparedPart {
    match part {
        MessagePart::AdaptiveCard { content_json, .. } => {
            let lines = summarize_adaptive_card(content_json);
            if lines.is_empty() {
                PreparedPart::CardWithoutText(stand_in.into())
            } else {
                PreparedPart::Card(lines.into_iter().map(Arc::from).collect())
            }
        }
        MessagePart::CodeBlock { source, language } => PreparedPart::Code {
            source: source.as_str().into(),
            colours: code_syntax_colours(source, language.as_deref()),
        },
        _ => PreparedPart::AsSent,
    }
}
