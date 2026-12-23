//! Teams message HTML read as plain text.
//! The calendar's `chatsvc::strip_html` makes one line and stays as it is.

use super::*;

/// The text of one message, with its line breaks and «label (address)» for a link.
pub(super) fn readable_body(content: &str) -> String {
    readable(content, LinkStyle::LabelAndAddress)
}

/// The same message as the latest line of the list: one line, and a link reads as its label.
pub(super) fn readable_latest_line(content: &str) -> String {
    one_line(&readable(content, LinkStyle::LabelOnly))
}

/// Line breaks become single spaces.
pub(super) fn one_line(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// One link of a message whose words are not its address.
struct LabelledLink {
    /// «label (address)», as the message reads.
    words: String,
    label: String,
    address: String,
}

/// Whether `text` may still hold «label (address)», so an edit needs the message it replaces.
pub(super) fn may_hold_a_link(text: &str) -> bool {
    text.split(" (").skip(1).any(|after| {
        after.split_once(')').is_some_and(|(address, _)| {
            !address.contains(char::is_whitespace)
                && (address.contains([':', '@']) || address.starts_with('+'))
        })
    })
}

/// The HTML of an edited text. A link of `original` whose «label (address)» still stands in
/// `text` is written as that link again, so an edit adds no address and loses no link.
pub(super) fn edited_html(text: &str, original: &str) -> String {
    let mut html = escape_plain_text(&text.replace("\r\n", "\n"));
    let mut lines = Lines::default();
    read_into(&mut lines, original, LinkStyle::LabelAndAddress);
    for link in lines.labelled {
        let anchor = format!(
            "<a href=\"{}\">{}</a>",
            escape_plain_text(&link.address).replace('"', "&quot;"),
            escape_plain_text(&link.label)
        );
        html = html.replace(&escape_plain_text(&link.words), &anchor);
    }
    html.replace('\n', "<br>")
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LinkStyle {
    LabelAndAddress,
    LabelOnly,
}

fn readable(content: &str, links: LinkStyle) -> String {
    // A `Text` message is not HTML: it reads as written.
    if !content.contains('<') {
        return content.to_owned();
    }
    let mut lines = Lines::default();
    read_into(&mut lines, content, links);
    lines.finish()
}

fn read_into(lines: &mut Lines, content: &str, links: LinkStyle) {
    let html = inline_emoji_img_alts(content);
    let mut rest = html.as_str();
    while let Some(open) = rest.find('<') {
        lines.text(&rest[..open]);
        let after = &rest[open + 1..];
        let close = after.find('>').unwrap_or(after.len());
        lines.tag(&after[..close]);
        if links == LinkStyle::LabelAndAddress {
            lines.link(&after[..close]);
        }
        rest = after.get(close + 1..).unwrap_or("");
    }
    lines.text(rest);
}

/// The text as it grows, tag by tag.
#[derive(Default)]
struct Lines {
    out: String,
    /// The open link: where its label starts, and its address as written.
    link: Option<(usize, String)>,
    /// The links that read as «label (address)».
    labelled: Vec<LabelledLink>,
}

impl Lines {
    fn text(&mut self, text: &str) {
        // Whitespace in the markup is one space; a non-breaking space is decoded later.
        for c in text.chars() {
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
            "p" | "li" | "div" | "blockquote" => self.line_start(),
            "br" => self.out.push('\n'),
            _ => self.space(),
        }
    }

    /// Links are read here only: «label (address)», so that no address is lost.
    fn link(&mut self, tag: &str) {
        match tag_name(tag).as_str() {
            "a" if !tag.starts_with('/') => {
                self.link = html_attr(tag, "href").map(|address| (self.out.len(), address));
            }
            "a" => {
                if let Some((start, address)) = self.link.take() {
                    // A mail address and a phone number read without their scheme.
                    let shown = address
                        .strip_prefix("mailto:")
                        .or_else(|| address.strip_prefix("tel:"))
                        .unwrap_or(&address);
                    let label = decode_entities(self.out[start..].trim());
                    // An anchor inside the page has no scheme: nothing to follow by hand.
                    if address.contains(':') && !label.is_empty() && label != decode_entities(shown)
                    {
                        self.labelled.push(LabelledLink {
                            words: format!("{label} ({})", decode_entities(shown)),
                            label,
                            address: decode_entities(&address),
                        });
                        let added = format!(" ({shown})");
                        self.out.push_str(&added);
                    }
                }
            }
            _ => {}
        }
    }

    fn finish(self) -> String {
        let mut lines: Vec<String> = self
            .out
            .split('\n')
            .map(|line| {
                decode_entities(line)
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect();
        // One blank line stays; more say nothing more.
        lines.dedup_by(|next, kept| next.is_empty() && kept.is_empty());
        lines.join("\n").trim().to_owned()
    }
}

/// The element name of `a href="…"`, `/p` or `br/`, lower case.
fn tag_name(tag: &str) -> String {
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
