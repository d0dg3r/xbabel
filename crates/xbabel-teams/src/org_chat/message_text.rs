//! Teams message HTML read as plain text.
//! The calendar's `chatsvc::strip_html` makes one line and stays as it is.

use super::*;
use std::ops::Range;
use xbabel_core::{MessageLink, is_web_link};

/// The `messagetype` of a message that is plain text. Any other content is HTML, tags or none.
pub(super) const PLAIN_TEXT: &str = "Text";

/// The text of one message with its line breaks, and the links beside it. A web link reads as
/// its label; any other address cannot be opened and stays in brackets.
pub(super) fn readable_body(content: &str, message_type: &str) -> (String, Vec<MessageLink>) {
    readable(content, message_type, LinkStyle::LabelAndAddress)
}

/// The same message as the latest line of the list: one line, and a link reads as its label.
pub(super) fn readable_latest_line(content: &str, message_type: &str) -> String {
    one_line(&readable(content, message_type, LinkStyle::LabelOnly).0)
}

/// Line breaks become single spaces.
fn one_line(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The HTML of an edited text. A link of `original` whose label was left alone is written as
/// that link again, so an edit loses no link.
pub(super) fn edited_html(text: &str, original: &str, message_type: &str) -> String {
    let text = text.replace("\r\n", "\n");
    // The words the composer was given: the message without its code blocks.
    let words = split_message_code_blocks(original).text;
    let (body, links) = readable_body(&words, message_type);
    let mut html = String::new();
    let mut written = 0;
    for link in carried_links(&body, &links, &text) {
        if link.range.start < written {
            continue;
        }
        let mut end = link.range.end;
        // An address that cannot be opened stands in brackets behind its label.
        if !is_web_link(&link.target) {
            let brackets = link.address_in_brackets();
            if text[end..].starts_with(&brackets) {
                end += brackets.len();
            } else if text[link.range.clone()] != *link.shown_address() {
                continue;
            }
        }
        html.push_str(&escape_plain_text(&text[written..link.range.start]));
        html.push_str(&format!(
            "<a href=\"{}\">{}</a>",
            escape_plain_text(&link.target).replace('"', "&quot;"),
            escape_plain_text(&text[link.range.clone()])
        ));
        written = end;
    }
    html.push_str(&escape_plain_text(&text[written..]));
    html.replace('\n', "<br>")
}

/// Where the links of `body` stand in `text`, an edit of it. A link whose label was changed or
/// taken out is left behind, and so is one that could now be taken for an equal word.
pub(super) fn carried_links(body: &str, links: &[MessageLink], text: &str) -> Vec<MessageLink> {
    let same_start: usize = body
        .chars()
        .zip(text.chars())
        .take_while(|(was, is)| was == is)
        .map(|(c, _)| c.len_utf8())
        .sum();
    let same_end: usize = body
        .chars()
        .rev()
        .zip(text.chars().rev())
        .take_while(|(was, is)| was == is)
        .map(|(c, _)| c.len_utf8())
        .sum();
    let body_addresses = bracketed_addresses(links, body);
    let text_addresses = bracketed_addresses(links, text);
    let mut carried: Vec<MessageLink> = Vec::new();
    for link in links {
        let Some(label) = body.get(link.range.clone()) else {
            continue;
        };
        let glued_before = glued(body, &link.range);
        let free = |range: &Range<usize>, carried: &[MessageLink]| {
            let glued_now = glued(text, range);
            text.get(range.clone()) == Some(label)
                && outside(&text_addresses, range)
                && (glued_before.0 || !glued_now.0)
                && (glued_before.1 || !glued_now.1)
                && carried
                    .iter()
                    .all(|other| range.end <= other.range.start || range.start >= other.range.end)
        };
        let before = occurrences(body, label, &body_addresses);
        let now = occurrences(text, label, &text_addresses);
        let range = if before.len() == 1 && now.len() == 1 {
            now.into_iter().next()
        } else {
            // One of several equal words: it is known by the words around it.
            let previous = word_before(body, link.range.start);
            let next = word_after(body, address_end(&body_addresses, link.range.end));
            // In the unchanged start or end of the text, neighbour included, it did not move.
            let in_start = same_start == body.len()
                || (link.range.end < same_start && next.is_some_and(|(end, _)| end < same_start));
            let in_end = same_end == body.len()
                || previous.is_some_and(|(start, _)| start > body.len() - same_end);
            let unmoved = if in_start {
                Some(link.range.clone())
            } else if in_end {
                text.len()
                    .checked_sub(body.len() - link.range.start)
                    .map(|start| start..start + label.len())
            } else {
                None
            };
            let around = (previous.map(|(_, word)| word), next.map(|(_, word)| word));
            unmoved.filter(|range| free(range, &carried)).or_else(|| {
                let as_before = |text: &str, addresses: &[Range<usize>], range: &Range<usize>| {
                    let previous = word_before(text, range.start).map(|(_, word)| word);
                    let next = word_after(text, address_end(addresses, range.end));
                    (previous, next.map(|(_, word)| word)) == around
                };
                let alike = before
                    .iter()
                    .filter(|range| as_before(body, &body_addresses, range));
                let mut found = now
                    .iter()
                    .filter(|range| as_before(text, &text_addresses, range));
                match (alike.count(), found.next(), found.next()) {
                    (1, Some(range), None) => Some(range.clone()),
                    _ => None,
                }
            })
        };
        if let Some(range) = range.filter(|range| free(range, &carried)) {
            carried.push(MessageLink {
                range,
                target: link.target.clone(),
            });
        }
    }
    carried.sort_by_key(|link| link.range.start);
    carried
}

/// The word that ends last before `at`, and where it starts.
fn word_before(text: &str, at: usize) -> Option<(usize, &str)> {
    let head = text
        .get(..at)?
        .trim_end_matches(|c: char| !c.is_alphanumeric());
    let start = head
        .char_indices()
        .rev()
        .take_while(|(_, c)| c.is_alphanumeric())
        .last()?
        .0;
    Some((start, &head[start..]))
}

/// The first word from `at` on, and where it ends.
fn word_after(text: &str, at: usize) -> Option<(usize, &str)> {
    let tail = text
        .get(at..)?
        .trim_start_matches(|c: char| !c.is_alphanumeric());
    let length = tail
        .find(|c: char| !c.is_alphanumeric())
        .unwrap_or(tail.len());
    let start = text.len() - tail.len();
    (length > 0).then(|| (start + length, &tail[..length]))
}

/// Where the words at `end` are over, their bracketed address included.
fn address_end(addresses: &[Range<usize>], end: usize) -> usize {
    addresses
        .iter()
        .find(|address| address.start == end)
        .map_or(end, |address| address.end)
}

/// Where `text` shows the address of a link that cannot be opened, in its brackets. No other
/// link has its words there.
fn bracketed_addresses(links: &[MessageLink], text: &str) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    for link in links.iter().filter(|link| !is_web_link(&link.target)) {
        let brackets = link.address_in_brackets();
        found.extend(
            text.match_indices(&brackets)
                .map(|(start, _)| start..start + brackets.len()),
        );
    }
    found
}

/// Whether `range` overlaps none of `taken`.
fn outside(taken: &[Range<usize>], range: &Range<usize>) -> bool {
    taken
        .iter()
        .all(|other| range.end <= other.start || range.start >= other.end)
}

/// Where `label` stands in `text`, the bracketed addresses aside.
fn occurrences(text: &str, label: &str, addresses: &[Range<usize>]) -> Vec<Range<usize>> {
    text.match_indices(label)
        .map(|(start, _)| start..start + label.len())
        .filter(|range| outside(addresses, range))
        .collect()
}

/// Whether a letter or digit stands right before and right after `range`.
fn glued(text: &str, range: &Range<usize>) -> (bool, bool) {
    let letter = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    (
        letter(text.get(..range.start).and_then(|s| s.chars().next_back())),
        letter(text.get(range.end..).and_then(|s| s.chars().next())),
    )
}

/// Stand around the label of a link while the text is put together. No message keeps them.
const LINK_OPEN: char = '\u{FDD0}';
const LINK_CLOSE: char = '\u{FDD1}';

#[derive(Clone, Copy, PartialEq, Eq)]
enum LinkStyle {
    LabelAndAddress,
    LabelOnly,
}

fn readable(content: &str, message_type: &str, links: LinkStyle) -> (String, Vec<MessageLink>) {
    if message_type == PLAIN_TEXT {
        return (content.to_owned(), Vec::new());
    }
    // Without tags the line breaks are the ones in the content.
    if !content.contains('<') {
        return (decode_entities(content), Vec::new());
    }
    let mut lines = Lines {
        style: links,
        out: String::new(),
        link: None,
        targets: Vec::new(),
    };
    let html = inline_emoji_img_alts(content);
    let mut rest = html.as_str();
    while let Some(open) = rest.find('<') {
        lines.text(&rest[..open]);
        let after = &rest[open + 1..];
        let close = after.find('>').unwrap_or(after.len());
        lines.tag(&after[..close]);
        lines.link(&after[..close]);
        rest = after.get(close + 1..).unwrap_or("");
    }
    lines.text(rest);
    lines.finish()
}

/// Elements that stand inside a word: they add no space. Any other element, a table cell or an
/// unknown one, separates words.
const INLINE_ELEMENTS: [&str; 33] = [
    "a", "abbr", "acronym", "b", "bdi", "bdo", "big", "cite", "code", "del", "dfn", "em", "font",
    "i", "ins", "kbd", "label", "mark", "nobr", "q", "s", "samp", "small", "span", "strike",
    "strong", "sub", "sup", "time", "tt", "u", "var", "wbr",
];

/// The text as it grows, tag by tag.
struct Lines {
    style: LinkStyle,
    out: String,
    /// The open link: where its label starts, and its address as written.
    link: Option<(usize, String)>,
    /// Where each marked label leads, in the order of the text, and whether its address
    /// follows it in brackets.
    targets: Vec<(String, bool)>,
}

impl Lines {
    fn text(&mut self, text: &str) {
        // Whitespace in the markup is one space; a non-breaking space is decoded later.
        for c in text
            .chars()
            .filter(|c| !matches!(*c, LINK_OPEN | LINK_CLOSE))
        {
            if c.is_ascii_whitespace() {
                self.space();
            } else {
                self.out.push(c);
            }
        }
    }

    fn space(&mut self) {
        if !self.out.is_empty() && !self.out.ends_with([' ', '\n']) {
            self.out.push(' ');
        }
    }

    fn line_start(&mut self) {
        if !self.out.is_empty() && !self.out.ends_with('\n') {
            self.out.push('\n');
        }
    }

    fn tag(&mut self, tag: &str) {
        match tag_name(tag).as_str() {
            name if INLINE_ELEMENTS.contains(&name) => {}
            "p" | "li" | "div" | "blockquote" | "tr" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                self.line_start()
            }
            "br" => self.out.push('\n'),
            _ => self.space(),
        }
    }

    /// Links are read here only: the label is marked, and the address goes beside the text.
    fn link(&mut self, tag: &str) {
        match tag_name(tag).as_str() {
            "a" if !tag.starts_with('/') => {
                self.link = html_attr(tag, "href").map(|address| (self.out.len(), address));
            }
            "a" => {
                if let Some((start, address)) = self.link.take() {
                    self.close_link(start, &address);
                }
            }
            _ => {}
        }
    }

    fn close_link(&mut self, start: usize, address: &str) {
        let written = &self.out[start..];
        let label = decode_entities(written.trim());
        // An anchor inside the page has no scheme: nothing to follow.
        if !address.contains(':') || label.trim().is_empty() {
            return;
        }
        let from = start + written.len() - written.trim_start().len();
        let to = start + written.trim_end().len();
        self.out.insert(to, LINK_CLOSE);
        self.out.insert(from, LINK_OPEN);
        let target = decode_entities(address);
        // Only a web address can be opened, so any other stays in the text.
        let link = MessageLink {
            range: 0..0,
            target,
        };
        let bracketed = self.style == LinkStyle::LabelAndAddress
            && !is_web_link(&link.target)
            && label != link.shown_address();
        self.targets.push((link.target, bracketed));
    }

    /// The text without doubled spaces and blank lines, and each marked label as a link on it.
    fn finish(self) -> (String, Vec<MessageLink>) {
        let decoded = decode_entities(&self.out);
        let mut body = String::new();
        let mut links = Vec::new();
        let mut targets = self.targets.into_iter();
        let (mut breaks, mut space, mut opening, mut start) = (0_usize, false, false, None);
        for c in decoded.chars() {
            match c {
                LINK_OPEN => opening = true,
                LINK_CLOSE => {
                    if let (Some(start), Some((target, bracketed))) = (start.take(), targets.next())
                    {
                        let link = MessageLink {
                            range: start..body.len(),
                            target,
                        };
                        if bracketed {
                            body.push_str(&link.address_in_brackets());
                        }
                        links.push(link);
                    }
                }
                '\n' => (breaks, space) = (breaks + 1, false),
                c if c.is_whitespace() => space = true,
                c => {
                    if !body.is_empty() {
                        match breaks {
                            0 if space => body.push(' '),
                            0 => {}
                            // One blank line stays; more say nothing more.
                            _ => body.push_str(&"\n\n"[..breaks.min(2)]),
                        }
                    }
                    (breaks, space) = (0, false);
                    if std::mem::take(&mut opening) {
                        start = Some(body.len());
                    }
                    body.push(c);
                }
            }
        }
        (body, links)
    }
}

/// The element name of `a href="…"`, `/p` or `br/`, lower case.
pub(super) fn tag_name(tag: &str) -> String {
    tag.trim_start_matches('/')
        .split(|c: char| c.is_ascii_whitespace() || c == '/')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
}

/// The entities the calendar helper knows, read in one pass: `&amp;lt;` ends as `&lt;`.
fn decode_entities(text: &str) -> String {
    const ENTITIES: [(&str, char); 6] = [
        ("&nbsp;", ' '),
        ("&amp;", '&'),
        ("&lt;", '<'),
        ("&gt;", '>'),
        ("&quot;", '"'),
        ("&#39;", '\''),
    ];
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let (shown, length) = ENTITIES
            .into_iter()
            .find(|(entity, _)| rest.starts_with(entity))
            .map_or(('&', 1), |(entity, shown)| (shown, entity.len()));
        out.push(shown);
        rest = &rest[length..];
    }
    out.push_str(rest);
    out
}

fn inline_emoji_img_alts(html: &str) -> String {
    const EMOJI_MARKER: &str = "http://schema.skype.com/Emoji";
    if !html.contains(EMOJI_MARKER) {
        return html.to_owned();
    }
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(at) = rest.find("<img") {
        out.push_str(&rest[..at]);
        let after = &rest[at..];
        let Some(end) = after.find('>') else {
            out.push_str(after);
            rest = "";
            break;
        };
        let tag = &after[..=end];
        rest = &after[end + 1..];
        if tag.contains(EMOJI_MARKER) {
            if let Some(alt) = html_attr(tag, "alt") {
                out.push_str(&alt);
            }
        } else {
            out.push_str(tag);
        }
    }
    out.push_str(rest);
    out
}
