//! Shared D-Bus address unescape and little-endian header codec.
//! StatusNotifier and the GlobalShortcuts portal both speak this shape.

use std::io::{Read, Write};
use std::os::unix::net::UnixStream;

pub(crate) fn external_uid_token(uid: u32) -> String {
    let decimal = uid.to_string();
    let mut token = String::with_capacity(decimal.len() * 2);
    for byte in decimal.bytes() {
        token.push_str(&format!("{byte:02x}"));
    }
    token
}

pub(crate) fn unix_bus_path(address: &str) -> Option<std::path::PathBuf> {
    let spec = address.split(',').next()?;
    let path = spec.strip_prefix("unix:path=")?;
    let path = dbus_unescape(path);
    if path.is_empty() {
        return None;
    }
    Some(std::path::PathBuf::from(path))
}

fn dbus_unescape(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let Ok(value) = u8::from_str_radix(&raw[index + 1..index + 3], 16)
        {
            out.push(value);
            index += 3;
            continue;
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub(crate) struct DbusMessage {
    pub kind: u8,
    #[cfg_attr(not(test), allow(dead_code))]
    pub serial: u32,
    pub reply_serial: Option<u32>,
    pub path: Option<String>,
    pub interface: Option<String>,
    pub member: Option<String>,
    pub sender: Option<String>,
    #[cfg_attr(not(test), allow(dead_code))]
    pub destination: Option<String>,
    #[cfg_attr(not(test), allow(dead_code))]
    pub signature: Option<String>,
    pub body: Vec<u8>,
}

pub(crate) fn read_message(stream: &mut UnixStream) -> std::io::Result<DbusMessage> {
    let mut header = [0u8; 16];
    stream.read_exact(&mut header)?;
    if header[0] != b'l' {
        return Err(std::io::Error::other("dbus endian"));
    }
    let body_len = u32::from_le_bytes(header[4..8].try_into().unwrap_or([0; 4])) as usize;
    let fields_len = u32::from_le_bytes(header[12..16].try_into().unwrap_or([0; 4])) as usize;
    if body_len > 1_048_576 || fields_len > 65_536 {
        return Err(std::io::Error::other("dbus size"));
    }
    let mut fields = vec![0u8; fields_len];
    stream.read_exact(&mut fields)?;
    let pad = (8 - ((16 + fields_len) % 8)) % 8;
    if pad > 0 {
        let mut padding = vec![0u8; pad];
        stream.read_exact(&mut padding)?;
    }
    let mut body = vec![0u8; body_len];
    if body_len > 0 {
        stream.read_exact(&mut body)?;
    }
    let parsed = parse_fields(&fields);
    Ok(DbusMessage {
        kind: header[1],
        serial: u32::from_le_bytes(header[8..12].try_into().unwrap_or([0; 4])),
        reply_serial: parsed.reply_serial,
        path: parsed.path,
        interface: parsed.interface,
        member: parsed.member,
        sender: parsed.sender,
        destination: parsed.destination,
        signature: parsed.signature,
        body,
    })
}

struct ParsedFields {
    path: Option<String>,
    interface: Option<String>,
    member: Option<String>,
    sender: Option<String>,
    destination: Option<String>,
    signature: Option<String>,
    reply_serial: Option<u32>,
}

fn parse_fields(buf: &[u8]) -> ParsedFields {
    let mut parsed = ParsedFields {
        path: None,
        interface: None,
        member: None,
        sender: None,
        destination: None,
        signature: None,
        reply_serial: None,
    };
    let mut index = 0;
    while index < buf.len() {
        while index < buf.len() && index % 8 != 0 {
            index += 1;
        }
        if index >= buf.len() {
            break;
        }
        let code = buf[index];
        index += 1;
        let Some(sig_len) = buf.get(index).copied() else {
            break;
        };
        index += 1;
        if index + sig_len as usize >= buf.len() {
            break;
        }
        let sig = std::str::from_utf8(&buf[index..index + sig_len as usize]).unwrap_or("");
        index += sig_len as usize + 1;
        match sig {
            "s" | "o" => {
                let Some(value) = parse_string(buf, &mut index) else {
                    break;
                };
                match code {
                    1 => parsed.path = Some(value),
                    2 => parsed.interface = Some(value),
                    3 => parsed.member = Some(value),
                    6 => parsed.destination = Some(value),
                    7 => parsed.sender = Some(value),
                    _ => {}
                }
            }
            "g" => {
                let Some(len) = buf.get(index).copied() else {
                    break;
                };
                let sig_end = index + 1 + len as usize;
                if let Some(bytes) = buf.get(index + 1..sig_end) {
                    parsed.signature = Some(String::from_utf8_lossy(bytes).into_owned());
                }
                index = sig_end + 1;
            }
            "u" => {
                index = align_index(index, 4);
                let Some(bytes) = buf.get(index..index + 4) else {
                    break;
                };
                let value = u32::from_le_bytes(bytes.try_into().unwrap_or([0; 4]));
                index += 4;
                if code == 5 {
                    parsed.reply_serial = Some(value);
                }
            }
            _ => break,
        }
    }
    parsed
}

pub(crate) fn parse_i32(buf: &[u8], index: &mut usize) -> Option<i32> {
    *index = align_index(*index, 4);
    let bytes = buf.get(*index..*index + 4)?;
    *index += 4;
    Some(i32::from_le_bytes(bytes.try_into().ok()?))
}

pub(crate) fn parse_string(buf: &[u8], index: &mut usize) -> Option<String> {
    *index = align_index(*index, 4);
    let bytes = buf.get(*index..*index + 4)?;
    let len = u32::from_le_bytes(bytes.try_into().ok()?) as usize;
    *index += 4;
    let text = buf.get(*index..*index + len)?;
    if buf.get(*index + len) != Some(&0) {
        return None;
    }
    *index += len + 1;
    String::from_utf8(text.to_vec()).ok()
}

pub(crate) fn body_u32(body: &[u8]) -> Option<u32> {
    let bytes = body.get(0..4)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}

fn align_index(index: usize, alignment: usize) -> usize {
    index.div_ceil(alignment) * alignment
}

pub(crate) fn align_to(buf: &mut Vec<u8>, alignment: usize) {
    while !buf.len().is_multiple_of(alignment) {
        buf.push(0);
    }
}

pub(crate) fn push_u32(buf: &mut Vec<u8>, value: u32) {
    align_to(buf, 4);
    buf.extend_from_slice(&value.to_le_bytes());
}

pub(crate) fn push_i32(buf: &mut Vec<u8>, value: i32) {
    align_to(buf, 4);
    buf.extend_from_slice(&value.to_le_bytes());
}

pub(crate) fn push_str(buf: &mut Vec<u8>, value: &str) {
    let len = u32::try_from(value.len()).unwrap_or(0);
    push_u32(buf, len);
    buf.extend_from_slice(value.as_bytes());
    buf.push(0);
}

pub(crate) fn push_sig(buf: &mut Vec<u8>, value: &str) {
    buf.push(u8::try_from(value.len()).unwrap_or(0));
    buf.extend_from_slice(value.as_bytes());
    buf.push(0);
}

pub(crate) fn push_field(
    buf: &mut Vec<u8>,
    code: u8,
    signature: &str,
    value: impl FnOnce(&mut Vec<u8>),
) {
    align_to(buf, 8);
    buf.push(code);
    push_sig(buf, signature);
    value(buf);
}

pub(crate) fn begin_array(buf: &mut Vec<u8>, element_align: usize) -> (usize, usize) {
    align_to(buf, 4);
    let len_at = buf.len();
    buf.extend_from_slice(&0u32.to_le_bytes());
    align_to(buf, element_align);
    (len_at, buf.len())
}

pub(crate) fn end_array(buf: &mut [u8], len_at: usize, start: usize) {
    let len = u32::try_from(buf.len() - start).unwrap_or(0);
    buf[len_at..len_at + 4].copy_from_slice(&len.to_le_bytes());
}

pub(crate) fn fields_for(
    destination: Option<&str>,
    path: &str,
    interface: &str,
    member: &str,
    signature: &str,
) -> Vec<u8> {
    let mut fields = Vec::new();
    if let Some(destination) = destination {
        push_field(&mut fields, 6, "s", |buf| push_str(buf, destination));
    }
    push_field(&mut fields, 1, "o", |buf| push_str(buf, path));
    push_field(&mut fields, 2, "s", |buf| push_str(buf, interface));
    push_field(&mut fields, 3, "s", |buf| push_str(buf, member));
    if !signature.is_empty() {
        push_field(&mut fields, 8, "g", |buf| push_sig(buf, signature));
    }
    fields
}

pub(crate) fn next_serial(serial: &mut u32) -> u32 {
    let current = *serial;
    *serial = serial.wrapping_add(1);
    if *serial == 0 {
        *serial = 1;
    }
    current
}

pub(crate) fn write_message(
    stream: &mut UnixStream,
    kind: u8,
    serial: u32,
    fields: &[u8],
    body: &[u8],
) -> std::io::Result<()> {
    let mut out = vec![b'l', kind, 0, 1];
    out.extend_from_slice(&u32::try_from(body.len()).unwrap_or(0).to_le_bytes());
    out.extend_from_slice(&serial.to_le_bytes());
    out.extend_from_slice(&u32::try_from(fields.len()).unwrap_or(0).to_le_bytes());
    out.extend_from_slice(fields);
    while out.len() % 8 != 0 {
        out.push(0);
    }
    out.extend_from_slice(body);
    stream.write_all(&out)
}

#[cfg(test)]
mod tests {
    use super::external_uid_token;

    #[test]
    fn external_auth_token_is_the_hex_of_the_decimal_uid() {
        assert_eq!(external_uid_token(1000), "31303030");
        assert_eq!(external_uid_token(0), "30");
    }
}
