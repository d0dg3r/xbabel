//! The tags of Teams message HTML. Reading a message and locking its edit share this scanner,
//! so both see the same elements.

/// One tag of a message.
pub(super) struct Tag<'a> {
    /// Where its `<` stands.
    pub(super) at: usize,
    /// What stands between `<` and `>`.
    pub(super) inner: &'a str,
    /// Where the words behind it start.
    pub(super) end: usize,
    /// Without its `>` it takes the rest of the message with it.
    pub(super) closed: bool,
}

/// The tags of `html` in order, in one pass.
pub(super) fn tags(html: &str) -> impl Iterator<Item = Tag<'_>> {
    let mut from = 0;
    std::iter::from_fn(move || {
        let at = from + html[from..].find('<')?;
        let after = &html[at + 1..];
        let close = if after.starts_with("!--") {
            after.find("-->").map(|end| end + "--".len())
        } else {
            scan_tag(after, |_, _| {})
        };
        let inner = &after[..close.unwrap_or(after.len())];
        from = close.map_or(html.len(), |close| at + 1 + close + 1);
        Some(Tag {
            at,
            inner,
            end: from,
            closed: close.is_some(),
        })
    })
}

/// The element name of `a href="…"`, `/p` or `br/`, lower case.
pub(super) fn tag_name(tag: &str) -> String {
    tag.trim_start_matches('/')
        .split(|c: char| c.is_ascii_whitespace() || c == '/')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
}

/// The value of the attribute `name` of one tag, with or without its angle brackets.
pub(super) fn html_attr(tag: &str, name: &str) -> Option<String> {
    let mut found = None;
    scan_tag(tag, |attribute, value| {
        if found.is_none() && attribute.eq_ignore_ascii_case(name) {
            found = Some(value.to_owned());
        }
    });
    found
}

/// Walks one tag, hands each attribute to `visit` and answers where its `>` stands. A `>`
/// inside a quoted value is part of the value.
fn scan_tag<'a>(tag: &'a str, mut visit: impl FnMut(&'a str, &'a str)) -> Option<usize> {
    let bytes = tag.as_bytes();
    let until = |from: usize, stop: fn(u8) -> bool| {
        bytes[from..]
            .iter()
            .position(|byte| stop(*byte))
            .map_or(bytes.len(), |length| from + length)
    };
    let space = |from: usize| until(from, |byte| !byte.is_ascii_whitespace());
    // The element name, and the slash before it.
    let slashes = until(0, |byte| byte != b'/');
    let mut at = until(slashes, |byte| {
        byte.is_ascii_whitespace() || byte == b'/' || byte == b'>'
    });
    loop {
        at = until(at, |byte| !byte.is_ascii_whitespace() && byte != b'/');
        if *bytes.get(at)? == b'>' {
            return Some(at);
        }
        let name_start = at;
        // The first byte belongs to the name, whatever it is, so the walk always moves on.
        at = until(at + 1, |byte| {
            byte.is_ascii_whitespace() || matches!(byte, b'=' | b'/' | b'>')
        });
        let name = &tag[name_start..at];
        at = space(at);
        if bytes.get(at) != Some(&b'=') {
            visit(name, "");
            continue;
        }
        at = space(at + 1);
        match bytes.get(at) {
            Some(&quote @ (b'"' | b'\'')) => {
                let start = at + 1;
                let length = bytes[start..].iter().position(|byte| *byte == quote)?;
                visit(name, &tag[start..start + length]);
                at = start + length + 1;
            }
            _ => {
                let start = at;
                at = until(at, |byte| byte.is_ascii_whitespace() || byte == b'>');
                visit(name, &tag[start..at]);
            }
        }
    }
}

/// The named entities of message text. Any other name is unknown.
const ENTITIES: [(&str, char); 74] = [
    ("nbsp", ' '),
    ("amp", '&'),
    ("lt", '<'),
    ("gt", '>'),
    ("quot", '"'),
    ("apos", '\''),
    ("euro", '€'),
    ("pound", '£'),
    ("yen", '¥'),
    ("cent", '¢'),
    ("auml", 'ä'),
    ("ouml", 'ö'),
    ("uuml", 'ü'),
    ("Auml", 'Ä'),
    ("Ouml", 'Ö'),
    ("Uuml", 'Ü'),
    ("szlig", 'ß'),
    ("agrave", 'à'),
    ("aacute", 'á'),
    ("acirc", 'â'),
    ("ccedil", 'ç'),
    ("egrave", 'è'),
    ("eacute", 'é'),
    ("ecirc", 'ê'),
    ("euml", 'ë'),
    ("igrave", 'ì'),
    ("iacute", 'í'),
    ("icirc", 'î'),
    ("iuml", 'ï'),
    ("ntilde", 'ñ'),
    ("ograve", 'ò'),
    ("oacute", 'ó'),
    ("ocirc", 'ô'),
    ("ugrave", 'ù'),
    ("uacute", 'ú'),
    ("ucirc", 'û'),
    ("Agrave", 'À'),
    ("Ccedil", 'Ç'),
    ("Egrave", 'È'),
    ("Eacute", 'É'),
    ("ndash", '–'),
    ("mdash", '—'),
    ("hellip", '…'),
    ("lsquo", '‘'),
    ("rsquo", '’'),
    ("sbquo", '‚'),
    ("ldquo", '“'),
    ("rdquo", '”'),
    ("bdquo", '„'),
    ("laquo", '«'),
    ("raquo", '»'),
    ("lsaquo", '‹'),
    ("rsaquo", '›'),
    ("copy", '©'),
    ("reg", '®'),
    ("trade", '™'),
    ("deg", '°'),
    ("plusmn", '±'),
    ("times", '×'),
    ("divide", '÷'),
    ("micro", 'µ'),
    ("middot", '·'),
    ("bull", '•'),
    ("sect", '§'),
    ("para", '¶'),
    ("frac12", '½'),
    ("frac14", '¼'),
    ("frac34", '¾'),
    ("sup2", '²'),
    ("sup3", '³'),
    ("larr", '←'),
    ("rarr", '→'),
    ("iexcl", '¡'),
    ("iquest", '¿'),
];

/// Longer than any entity: a name is looked for no further.
const ENTITY_LENGTH: usize = 40;

/// The entity `text` starts with: its character, if it is known, and its length. A `&` that
/// starts no `name;` or `#number;` is only itself.
fn entity(text: &str) -> Option<(Option<char>, usize)> {
    let end = text
        .bytes()
        .take(ENTITY_LENGTH)
        .position(|byte| byte == b';')?;
    let name = text.get(1..end)?;
    let shown = if let Some(number) = name.strip_prefix('#') {
        let (digits, radix) = match number.strip_prefix(['x', 'X']) {
            Some(digits) => (digits, 16),
            None => (number, 10),
        };
        if digits.is_empty() || !digits.chars().all(|digit| digit.is_digit(radix)) {
            return None;
        }
        u32::from_str_radix(digits, radix)
            .ok()
            .and_then(char::from_u32)
            .and_then(shown_character)
    } else {
        if name.is_empty() || !name.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
            return None;
        }
        ENTITIES
            .iter()
            .find(|(known, _)| *known == name)
            .map(|(_, shown)| *shown)
    };
    Some((shown, end + 1))
}

/// What a numbered entity shows. A control code (a browser reads some as other characters)
/// and a non-character are unknown; a non-breaking space is a space, as by name.
fn shown_character(c: char) -> Option<char> {
    match c {
        '\u{a0}' => Some(' '),
        '\t' | '\n' => Some(c),
        c if c.is_control() || ('\u{FDD0}'..='\u{FDEF}').contains(&c) => None,
        c => Some(c),
    }
}

/// The text with its entities as characters, read in one pass: `&amp;lt;` ends as `&lt;`. An
/// unknown one stays as written.
pub(super) fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let length = match entity(rest) {
            Some((Some(shown), length)) => {
                out.push(shown);
                length
            }
            _ => {
                out.push('&');
                1
            }
        };
        rest = &rest[length..];
    }
    out.push_str(rest);
    out
}

/// Whether `html` holds an entity whose character is not known.
pub(super) fn holds_unknown_entity(html: &str) -> bool {
    html.match_indices('&')
        .any(|(at, _)| matches!(entity(&html[at..]), Some((None, _))))
}
