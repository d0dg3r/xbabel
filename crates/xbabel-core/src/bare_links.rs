//! Bare web addresses in plain text: where each starts and where the sentence around it takes
//! over. The stream paints them as links, and a **Provider** whose service has to be told what a
//! link is reads the same rules.

use std::ops::Range;

use crate::is_web_link;

/// Where each bare `http` or `https` address stands in `body`.
pub fn bare_web_links(body: &str) -> Vec<Range<usize>> {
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
