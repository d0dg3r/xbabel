//! The iCalendar part of a raw MIME **MailMessage**: an inline `text/calendar` part or an
//! `.ics` attachment, decoded from its transfer encoding. A small hand split of RFC 2045/2046:
//! headers, multipart boundaries, quoted-printable and base64.

use base64::Engine as _;

/// The iCalendar text of `raw_mime`, or `None` when the message carries no calendar part.
pub fn calendar_text_from_mime(raw_mime: &str) -> Option<String> {
    calendar_text_of_entity(raw_mime)
}

fn calendar_text_of_entity(entity: &str) -> Option<String> {
    let (head, body) = split_head(entity);
    let headers = unfold_headers(head);
    let content_type = header(&headers, "content-type").unwrap_or("text/plain");
    let (mime_type, params) = split_value(content_type);
    if mime_type.starts_with("multipart/") {
        let boundary = param(&params, "boundary")?;
        return multipart_bodies(body, &boundary)
            .into_iter()
            .find_map(calendar_text_of_entity);
    }
    let file_name = header(&headers, "content-disposition")
        .and_then(|disposition| param(&split_value(disposition).1, "filename"))
        .or_else(|| param(&params, "name"));
    if !is_calendar_part(&mime_type, file_name.as_deref()) {
        return None;
    }
    let encoding = header(&headers, "content-transfer-encoding").unwrap_or("7bit");
    Some(decode_transfer_encoding(body.as_bytes(), encoding))
}

/// A calendar part: `text/calendar`, or any part whose file name ends in `.ics`.
pub(crate) fn is_calendar_part(mime_type: &str, file_name: Option<&str>) -> bool {
    mime_type.eq_ignore_ascii_case("text/calendar")
        || file_name.is_some_and(|name| name.to_ascii_lowercase().ends_with(".ics"))
}

/// Decodes a part body by its `Content-Transfer-Encoding`; text is read as UTF-8.
pub(crate) fn decode_transfer_encoding(body: &[u8], encoding: &str) -> String {
    let bytes = match encoding.trim().to_ascii_lowercase().as_str() {
        "quoted-printable" => decode_quoted_printable(body),
        "base64" => {
            let packed: Vec<u8> = body
                .iter()
                .copied()
                .filter(|byte| !byte.is_ascii_whitespace())
                .collect();
            base64::engine::general_purpose::STANDARD
                .decode(packed)
                .unwrap_or_default()
        }
        _ => body.to_vec(),
    };
    String::from_utf8_lossy(&bytes).into_owned()
}

fn decode_quoted_printable(body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(body.len());
    let mut i = 0;
    while i < body.len() {
        if body[i] != b'=' {
            out.push(body[i]);
            i += 1;
            continue;
        }
        match (body.get(i + 1), body.get(i + 2)) {
            (Some(b'\r'), Some(b'\n')) => i += 3,
            (Some(b'\n'), _) => i += 2,
            (Some(&high), Some(&low)) => match (hex(high), hex(low)) {
                (Some(high), Some(low)) => {
                    out.push(high << 4 | low);
                    i += 3;
                }
                _ => {
                    out.push(b'=');
                    i += 1;
                }
            },
            _ => {
                out.push(b'=');
                i += 1;
            }
        }
    }
    out
}

fn hex(digit: u8) -> Option<u8> {
    (digit as char).to_digit(16).map(|value| value as u8)
}

/// Head and body of an entity, split at the first empty line.
fn split_head(entity: &str) -> (&str, &str) {
    for separator in ["\r\n\r\n", "\n\n"] {
        if let Some(at) = entity.find(separator) {
            return (&entity[..at], &entity[at + separator.len()..]);
        }
    }
    (entity, "")
}

/// Header lines with continuation lines joined, names lowercased.
fn unfold_headers(head: &str) -> Vec<(String, String)> {
    let mut headers: Vec<(String, String)> = Vec::new();
    for line in head.lines() {
        let line = line.trim_end_matches('\r');
        if line.starts_with([' ', '\t']) {
            if let Some((_, value)) = headers.last_mut() {
                value.push(' ');
                value.push_str(line.trim());
            }
        } else if let Some((name, value)) = line.split_once(':') {
            headers.push((name.trim().to_ascii_lowercase(), value.trim().to_string()));
        }
    }
    headers
}

fn header<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.as_str())
}

/// `type/subtype; key=value; …` → lowercased type and lowercased-key parameters.
fn split_value(value: &str) -> (String, Vec<(String, String)>) {
    let mut parts = value.split(';');
    let mime_type = parts.next().unwrap_or("").trim().to_ascii_lowercase();
    let params = parts
        .filter_map(|part| part.split_once('='))
        .map(|(key, value)| {
            (
                key.trim().to_ascii_lowercase(),
                value.trim().trim_matches('"').to_string(),
            )
        })
        .collect();
    (mime_type, params)
}

fn param(params: &[(String, String)], name: &str) -> Option<String> {
    params
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.clone())
}

/// The body parts between `--boundary` lines; the line break before a delimiter belongs to it.
fn multipart_bodies<'a>(body: &'a str, boundary: &str) -> Vec<&'a str> {
    let delimiter = format!("--{boundary}");
    let mut parts = Vec::new();
    let mut start: Option<usize> = None;
    let mut offset = 0;
    for line in body.split_inclusive('\n') {
        let text = line.trim_end_matches(['\r', '\n']);
        if text == delimiter || text == format!("{delimiter}--") {
            if let Some(from) = start {
                parts.push(strip_last_line_break(&body[from..offset]));
            }
            if text != delimiter {
                break;
            }
            start = Some(offset + line.len());
        }
        offset += line.len();
    }
    parts
}

fn strip_last_line_break(part: &str) -> &str {
    part.strip_suffix("\r\n")
        .or_else(|| part.strip_suffix('\n'))
        .unwrap_or(part)
}
