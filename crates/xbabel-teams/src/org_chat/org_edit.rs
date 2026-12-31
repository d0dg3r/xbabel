//! Editing an own Org message: what its words cannot carry, and the write itself.
//! An edit never silently loses content.

use super::*;
use std::ops::Range;

/// The error of an edit that would take something out of the stored message.
pub const EDIT_WOULD_LOSE_CONTENT: &str = "org edit would lose content";

/// The words the composer holds, where the body also shows a quote.
pub(super) fn words_beside_a_quote(
    message: &Value,
    message_type: &str,
    body: &str,
) -> Option<String> {
    let content = message["content"].as_str().unwrap_or("");
    let range = own_range(message);
    if range == (0..content.len()) {
        return None;
    }
    let own = readable_body(&content[range], message_type).0;
    (own != body).then_some(own)
}

/// Where the user's own part of `content` stands. A reply quote before it, the forwarded
/// messages below it, and a reference to the quoted message or to a card before or after it, are
/// not the user's words and are kept as they are.
fn own_range(message: &Value) -> Range<usize> {
    let content = message["content"].as_str().unwrap_or("");
    let message_type = message["messagetype"].as_str().unwrap_or("");
    let cards = card_ids(message);
    let reference = |html: &str| reference_mark(html, &cards);
    // In plain text a quote would be typed words; only the reference is a mark of Teams.
    let quote = |html: &str| {
        (message_type != PLAIN_TEXT)
            .then(|| typed_quote(html, REPLY_TYPE))
            .flatten()
    };
    let forwards = message_type != PLAIN_TEXT && is_forward(message);
    let mut start = 0;
    loop {
        let rest = &content[start..];
        let at = rest.len() - rest.trim_start().len();
        let Some(length) = quote(&rest[at..]).or_else(|| reference(&rest[at..])) else {
            break;
        };
        start += at + length;
    }
    let mut end = content.len();
    loop {
        let head = content[start..end].trim_end();
        let marked = head
            .rfind("<attachment ")
            .filter(|at| reference(&head[*at..]) == Some(head.len() - at));
        let forwarded = || forwards.then(|| last_forward(head)).flatten();
        let Some(at) = marked.or_else(forwarded) else {
            break;
        };
        end = start + at;
    }
    start..end
}

const REPLY_TYPE: &str = "http://schema.skype.com/Reply";
const FORWARD_TYPE: &str = "http://schema.skype.com/Forward";

/// Whether the service holds where the forwarded messages in `message` come from. Only then
/// does the engine send them again with an edit.
fn is_forward(message: &Value) -> bool {
    message["properties"].as_object().is_some_and(|properties| {
        let names = properties.iter().filter(|(_, value)| !value.is_null());
        names
            .map(|(name, _)| name)
            .any(|name| name.starts_with("originalMessageContext"))
    })
}

/// Where the forwarded message at the very end of `html` starts.
fn last_forward(html: &str) -> Option<usize> {
    html.match_indices("<blockquote")
        .map(|(at, _)| at)
        .find(|at| typed_quote(&html[*at..], FORWARD_TYPE) == Some(html.len() - at))
}

/// The length of the quote of the type `kind` that `html` starts with.
fn typed_quote(html: &str, kind: &str) -> Option<usize> {
    let opening = tags(html).next()?;
    if opening.at != 0
        || tag_name(opening.inner) != "blockquote"
        || html_attr(opening.inner, "itemtype").as_deref() != Some(kind)
    {
        return None;
    }
    let mut depth = 0_usize;
    for tag in tags(html).filter(|tag| tag_name(tag.inner) == "blockquote") {
        if !tag.inner.starts_with('/') {
            depth += 1;
        } else {
            depth = depth.checked_sub(1)?;
            if depth == 0 {
                return Some(tag.end);
            }
        }
    }
    None
}

/// The length of the element `html` starts with, if it names a message by its id or one of the
/// `cards`. Any other `attachment` is content.
fn reference_mark(html: &str, cards: &[String]) -> Option<usize> {
    let (length, id) = attachment_mark(html)?;
    (id.bytes().all(|byte| byte.is_ascii_digit()) || cards.iter().any(|card| card == id))
        .then_some(length)
}

/// The ids by which the text of `message` names its cards.
fn card_ids(message: &Value) -> Vec<String> {
    property_objects(message, "cards")
        .unwrap_or_default()
        .iter()
        .filter_map(|card| card["cardClientId"].as_str())
        .map(str::to_owned)
        .collect()
}

/// The `messagetype` of an HTML message, beside `PLAIN_TEXT` the only one with words to edit.
const HTML_TEXT: &str = "RichText/Html";

/// Whether writing the words of `message` back would take something out of it.
pub(super) fn holds_unwritable(message: &Value) -> bool {
    let content = message["content"].as_str().unwrap_or("");
    let message_type = message["messagetype"].as_str().unwrap_or("");
    // A call event, a card or a recording has no words of the user's.
    if ![PLAIN_TEXT, HTML_TEXT].contains(&message_type) {
        return true;
    }
    let own = &content[own_range(message)];
    holds_property(message, "mentions")
        // The engine sends files and cards again, but only a list it can be sure of.
        || ["files", "cards"].iter().any(|name| {
            holds_property(message, name) && property_objects(message, name).is_none()
        })
        // A recording is the whole message; there are no words of the user's to change.
        || property_objects(message, "cards")
            .is_some_and(|cards| cards.iter().any(crate::voice_message::is_voice_card))
        || !split_message_code_blocks(own).code_blocks.is_empty()
        || (message_type == PLAIN_TEXT
            && own
                .match_indices("<attachment ")
                .any(|(at, _)| attachment_mark(&own[at..]).is_some()))
        || (message_type != PLAIN_TEXT
            && (has_unwritable_element(own)
                || holds_unknown_entity(own)
                || loses_a_link(own, message_type)))
}

/// Whether the property `name` can name anything. Only a missing or empty one is known not to;
/// a form this reader does not know counts.
fn holds_property(message: &Value, name: &str) -> bool {
    match message.pointer(&format!("/properties/{name}")) {
        None | Some(Value::Null) => false,
        Some(Value::Array(items)) => !items.is_empty(),
        Some(Value::String(text)) => !matches!(text.as_str(), "" | "[]"),
        Some(_) => true,
    }
}

/// The entries of the property `name`, if it is a list of objects, as such or as JSON text.
fn property_objects(message: &Value, name: &str) -> Option<Vec<Value>> {
    let listed = match message.pointer(&format!("/properties/{name}"))? {
        Value::Array(items) => items.clone(),
        Value::String(text) => serde_json::from_str(text).ok()?,
        _ => return None,
    };
    listed.iter().all(Value::is_object).then_some(listed)
}

/// Paragraphs, links and formatting: their words say what they hold.
const WORD_ELEMENTS: [&str; 31] = [
    "a",
    "b",
    "big",
    "blockquote",
    "br",
    "center",
    "del",
    "div",
    "em",
    "font",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "i",
    "ins",
    "li",
    "mark",
    "ol",
    "p",
    "s",
    "small",
    "span",
    "strike",
    "strong",
    "sub",
    "sup",
    "u",
    "ul",
];

/// Whether `html` holds an element that its words cannot be written back as. Anything unknown
/// counts.
fn has_unwritable_element(html: &str) -> bool {
    tags(html).any(|tag| {
        if !tag.closed {
            return true;
        }
        let tag = tag.inner;
        if tag.starts_with('/') || tag.starts_with("!--") {
            return false;
        }
        let name = tag_name(tag);
        match html_attr(tag, "itemtype") {
            Some(kind) => !(name == "img" && is_emoji_character(&kind, tag)),
            None => !WORD_ELEMENTS.contains(&name.as_str()),
        }
    })
}

/// Whether an `<a>` with an address reads as no link: the edit would write its words alone.
fn loses_a_link(html: &str, message_type: &str) -> bool {
    let addressed = tags(html)
        .filter(|tag| !tag.inner.starts_with('/') && tag_name(tag.inner) == "a")
        .filter(|tag| html_attr(tag.inner, "href").is_some_and(|href| !href.trim().is_empty()))
        .count();
    addressed > readable_body(html, message_type).1.len()
}

/// Teams stores an emoji as an image whose `alt` is the character, which the composer shows
/// and the edit writes back. An emoji that is only a picture has none.
fn is_emoji_character(kind: &str, tag: &str) -> bool {
    kind == EMOJI_ITEM_TYPE
        && html_attr(tag, "alt")
            .map(|alt| decode_entities(&alt))
            .is_some_and(|alt| !alt.is_ascii() && !alt.chars().any(char::is_alphabetic))
}

/// Reads through a transport that the write after it still needs.
struct Borrowed<'a, T>(&'a T);

impl<T: MessageTransport> MessageTransport for Borrowed<'_, T> {
    fn send(&self, request: Request) -> impl Future<Output = chatsvc::Result<ApiResponse>> {
        self.0.send(request)
    }
}

/// The HTML that puts `text` in place of the user's own words in `message`, or why it must not.
pub(crate) fn edited_message_html(message: &Value, text: &str) -> Result<String, ProviderError> {
    let original = message["content"]
        .as_str()
        .ok_or_else(|| ProviderError::new("Nachricht nicht gelesen, nichts geschrieben"))?;
    let message_type = message["messagetype"].as_str().unwrap_or("");
    // The message can have gained content since the list was loaded.
    if holds_unwritable(message) {
        return Err(ProviderError::new(EDIT_WOULD_LOSE_CONTENT));
    }
    let own = own_range(message);
    Ok(format!(
        "{}{}{}",
        &original[..own.start],
        edited_html(text, &original[own.clone()], message_type),
        &original[own.end..]
    ))
}

/// Edit own message text on an Org Conversation or Channel.
pub async fn edit_org_message<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    message_id: &str,
    text: &str,
    region: &str,
) -> Result<(), ProviderError> {
    // The links of the message live in its HTML only. Unread, nothing is written.
    let message = ChatListing::with_transport(Borrowed(&transport), region)
        .message(conversation_id, message_id)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let html = edited_message_html(&message, text)?;
    let messages = Messages::with_transport(transport, region);
    messages
        .edit_message(&ConversationRef::chat(conversation_id), message_id, &html)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
}
