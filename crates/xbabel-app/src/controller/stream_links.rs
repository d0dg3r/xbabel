//! The links of the open stream: which words of a message a click opens, and where they lead.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use xbabel_core::{ChatLine, MessageLink, NOT_A_WEB_LINK, UrlOpener, is_web_link};

use super::HubController;

impl HubController {
    /// Opens a link of the stream in the browser. Only a web address reaches `opener`; a refused
    /// or failed open is the chat status.
    pub(crate) fn open_stream_link(&mut self, target: &str, opener: &dyn UrlOpener) {
        let opened = if is_web_link(target) {
            opener.open_url(target).map_err(|err| err.to_string())
        } else {
            Err(NOT_A_WEB_LINK.to_string())
        };
        if let Err(raw) = opened {
            self.note_link_not_opened(raw);
        }
    }
}

/// The links of the open **Conversation**'s messages, so that painting it again reads no text.
#[derive(Default)]
pub(crate) struct FoundLinks(RefCell<Found>);

#[derive(Default)]
struct Found {
    conversation_id: String,
    /// By message id.
    messages: HashMap<String, Read>,
}

/// What was read of one message, and what it holds.
struct Read {
    body: String,
    named: Vec<MessageLink>,
    links: Arc<[MessageLink]>,
}

impl FoundLinks {
    /// The links of `line`, read once for as long as its words and named links stay.
    pub(crate) fn of(&self, conversation_id: &str, line: &ChatLine) -> Arc<[MessageLink]> {
        let mut found = self.0.borrow_mut();
        if found.conversation_id != conversation_id {
            found.conversation_id = conversation_id.to_string();
            found.messages.clear();
        }
        if let Some(read) = found.messages.get(&line.id)
            && read.body == line.body
            && read.named == line.links
        {
            return Arc::clone(&read.links);
        }
        let links: Arc<[MessageLink]> = links_of(&line.body, &line.links).into();
        found.messages.insert(
            line.id.clone(),
            Read {
                body: line.body.clone(),
                named: line.links.clone(),
                links: Arc::clone(&links),
            },
        );
        links
    }
}

/// Where each bare `http` or `https` address stands in `body`.
fn bare_links(body: &str) -> Vec<Range<usize>> {
    // Lower case keeps every byte where it was.
    let lower = body.to_ascii_lowercase();
    let mut found = Vec::new();
    let mut taken = 0;
    for (start, _) in lower.match_indices("http") {
        let scheme = &lower[start..];
        let inside_a_word = lower[..start]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric());
        if start < taken
            || inside_a_word
            || !(scheme.starts_with("http://") || scheme.starts_with("https://"))
        {
            continue;
        }
        let rest = &body[start..];
        let end = address_end(rest);
        taken = start + end;
        let address = without_trailing_punctuation(&rest[..end]);
        if is_web_link(address) {
            found.push(start..start + address.len());
        }
    }
    found
}

/// How far the address that starts `rest` runs: up to a space, a quote, a backtick or a `]`
/// that the address never opened.
fn address_end(rest: &str) -> usize {
    let mut open = 0_usize;
    rest.find(|c: char| {
        match c {
            '[' => open += 1,
            ']' if open == 0 => return true,
            ']' => open -= 1,
            _ => {}
        }
        c.is_whitespace()
            || c.is_control()
            || matches!(c, '<' | '>' | '"' | '`' | '«' | '»' | '“' | '”' | '„')
    })
    .unwrap_or(rest.len())
}

/// `address` without the sentence around it. A closing bracket stays when the address opens it.
fn without_trailing_punctuation(mut address: &str) -> &str {
    // How many closing brackets of each kind the address never opens, counted once.
    let unopened = |open: char, close: char| {
        let count = |wanted: char| address.matches(wanted).count();
        count(close).saturating_sub(count(open))
    };
    let mut round = unopened('(', ')');
    let mut square = unopened('[', ']');
    let mut curly = unopened('{', '}');
    let take = |left: &mut usize| {
        let takes = *left > 0;
        *left = left.saturating_sub(1);
        takes
    };
    while let Some(last) = address.chars().next_back() {
        let trailing = match last {
            '.' | ',' | ';' | ':' | '!' | '?' | '\'' | '*' | '~' => true,
            ')' => take(&mut round),
            ']' => take(&mut square),
            '}' => take(&mut curly),
            _ => !last.is_ascii() && !last.is_alphanumeric(),
        };
        if !trailing {
            break;
        }
        address = &address[..address.len() - last.len_utf8()];
    }
    address
}

/// The links of one message as the stream paints them. Words the **Provider** names lead where it
/// says, whatever they read as; an address it names that is no web address opens nothing, and its
/// words are not read again.
fn links_of(body: &str, named: &[MessageLink]) -> Vec<MessageLink> {
    let named: Vec<&MessageLink> = named
        .iter()
        .filter(|link| body.get(link.range.clone()).is_some())
        .collect();
    let mut links: Vec<MessageLink> = named
        .iter()
        .filter(|link| is_web_link(&link.target))
        .map(|&link| link.clone())
        .collect();
    let apart = |range: &Range<usize>| {
        named
            .iter()
            .all(|link| range.end <= link.range.start || range.start >= link.range.end)
    };
    links.extend(
        bare_links(body)
            .into_iter()
            .filter(apart)
            .map(|range| MessageLink {
                target: body[range.clone()].to_string(),
                range,
            }),
    );
    links.sort_by_key(|link| link.range.start);
    links
}
