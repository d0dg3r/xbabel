use super::*;

pub(super) fn direct_org_conversation(
    conversation_id: String,
    person: &DirectoryPerson,
) -> (ConversationSummary, Participant) {
    let participant = Participant {
        id: person.id.clone(),
        display_name: person.display_name.clone(),
        email: person.email.clone(),
    };
    let conversation = ConversationSummary {
        id: conversation_id,
        account_id: person.account_id.clone(),
        context: ContextKind::Work,
        kind: ConversationKind::Direct,
        title: person.display_name.clone(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    };
    (conversation, participant)
}

pub(super) fn directory_people_from_suggestions(
    suggestions: chatsvc::Suggestions,
    account_id: &AccountId,
    query: &str,
) -> Vec<DirectoryPerson> {
    suggestions
        .people
        .into_iter()
        .filter_map(|person| {
            let id = person.user_id.or(person.mri)?;
            let id = if let Some(rest) = id.strip_prefix("8:orgid:") {
                rest.rsplit(':').next().unwrap_or(rest).to_owned()
            } else if id.starts_with("8:live:") {
                id
            } else {
                id.rsplit(':').next().unwrap_or(&id).to_owned()
            };
            if id.is_empty() {
                return None;
            }
            let email = email_matching_query(
                &person.email_addresses,
                person.user_principal_name.as_deref(),
                query,
            );
            if query_has_domain(query) && email.is_none() {
                return None;
            }
            Some(DirectoryPerson {
                id,
                account_id: account_id.clone(),
                display_name: person.display_name,
                email,
            })
        })
        .collect()
}

pub(super) fn email_matching_query(
    email_addresses: &[String],
    user_principal_name: Option<&str>,
    query: &str,
) -> Option<String> {
    let mut addresses: Vec<String> = email_addresses.to_vec();
    if let Some(upn) = user_principal_name.filter(|upn| !upn.is_empty())
        && !addresses
            .iter()
            .any(|address| address.eq_ignore_ascii_case(upn))
    {
        addresses.push(upn.to_owned());
    }
    if query_has_domain(query) {
        let needle = query.to_lowercase();
        addresses
            .into_iter()
            .find(|address| address.to_lowercase().starts_with(&needle))
    } else {
        addresses.into_iter().next()
    }
}

pub(super) fn query_has_domain(query: &str) -> bool {
    matches!(
        query.split_once('@'),
        Some((local, domain)) if !local.is_empty() && !domain.is_empty()
    )
}

/// Opening an Org **DirectoryPerson** creates a 1:1 **Conversation** with a **Participant**.
pub async fn open_org_directory_person<T: MessageTransport>(
    transport: T,
    person: &DirectoryPerson,
    my_user_id: &str,
    region: &str,
) -> Result<(ConversationSummary, Participant), ProviderError> {
    let members = ThreadMembers::with_transport(transport, region);
    let conversation_id = members
        .create_one_to_one(&[my_user_id.to_owned(), person.id.clone()])
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(direct_org_conversation(conversation_id, person))
}

/// Search Org people via Substrate suggestions and map hits to **DirectoryPerson**.
pub async fn search_org_directory_people<T: CsaTransport + Clone>(
    transport: T,
    account_id: &AccountId,
    identity: SearchIdentity,
    query: &str,
) -> Result<Vec<DirectoryPerson>, ProviderError> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(Vec::new());
    }
    let search = SubstrateSearch::with_transport(
        transport.clone(),
        identity,
        "https://substrate.office.com",
    );
    let search_session = SearchSession::new();
    let suggestions = search
        .suggestions(&search_session, &suggestion_text(query))
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let mut people = people_matching_typed_address(
        directory_people_from_suggestions(suggestions, account_id, query),
        query,
    );
    append_external_directory_people(
        &mut people,
        UserProfiles::with_transport(transport, chatsvc::pins::DEFAULT_REGION),
        account_id,
        query,
    )
    .await;
    Ok(people)
}

pub(super) fn suggestion_text(query: &str) -> String {
    match query.split_once('@') {
        Some((local, domain)) if !local.is_empty() && !domain.is_empty() => format!("{local}@"),
        _ => query.to_owned(),
    }
}

pub(super) fn people_matching_typed_address(
    people: Vec<DirectoryPerson>,
    query: &str,
) -> Vec<DirectoryPerson> {
    let Some((local, domain)) = query.split_once('@') else {
        return people;
    };
    if local.is_empty() || domain.is_empty() {
        return people;
    }
    let query = query.to_lowercase();
    people
        .into_iter()
        .filter(|person| {
            person
                .email
                .as_deref()
                .is_some_and(|email| email.to_lowercase().starts_with(&query))
        })
        .collect()
}

pub(super) fn query_is_external_email(query: &str) -> bool {
    let Some((_, domain)) = query.split_once('@') else {
        return false;
    };
    let Some((_, tld)) = domain.rsplit_once('.') else {
        return false;
    };
    tld.len() >= 2 && !domain.starts_with('.') && !domain.ends_with('.')
}

pub(super) async fn append_external_directory_people<T: CsaTransport>(
    people: &mut Vec<DirectoryPerson>,
    profiles: UserProfiles<T>,
    account_id: &AccountId,
    query: &str,
) {
    if !query_is_external_email(query) {
        return;
    }
    let Ok(found) = profiles.search_external(query).await else {
        return;
    };
    for profile in found {
        if profile.user_id.is_empty() || people.iter().any(|person| person.id == profile.user_id) {
            continue;
        }
        let email = profile.email.or(profile.user_principal_name);
        let display_name = profile
            .display_name
            .filter(|name| !name.is_empty())
            .or_else(|| email.clone())
            .unwrap_or_else(|| profile.user_id.clone());
        people.push(DirectoryPerson {
            id: profile.user_id,
            account_id: account_id.clone(),
            display_name,
            email,
        });
    }
}

/// Fetch the first Org conversation page and map stored kinds to Hub summaries.
pub async fn list_org_conversations<T: MessageTransport>(
    transport: T,
    account_id: &AccountId,
    region: &str,
) -> Result<Vec<ConversationSummary>, ProviderError> {
    let listing = ChatListing::with_transport(transport, region);
    let page = listing
        .page(&listing.first_page_url(50))
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(summaries_from_conversations(
        &page.conversations,
        account_id,
        ContextKind::Work,
        "",
    ))
}

/// Fetch the first Org page and map Channel threads to Hub `ChannelSummary` rows.
pub async fn list_org_channels<T: MessageTransport>(
    transport: T,
    account_id: &AccountId,
    region: &str,
) -> Result<Vec<ChannelSummary>, ProviderError> {
    let listing = ChatListing::with_transport(transport, region);
    let page = listing
        .page(&listing.first_page_url(50))
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(channel_summaries_from_conversations(
        &page.conversations,
        account_id,
    ))
}

const LATEST_PAGE_SIZE: usize = 50;

/// Load the newest Org message page and return Hub lines oldest-first.
pub async fn latest_org_messages<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    region: &str,
) -> Result<Vec<ChatLine>, ProviderError> {
    latest_org_messages_for(transport, conversation_id, region, "").await
}

pub(super) async fn latest_org_messages_for<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    region: &str,
    my_user_id: &str,
) -> Result<Vec<ChatLine>, ProviderError> {
    let listing = ChatListing::with_transport(transport, region);
    let page = listing
        .messages(conversation_id, None, LATEST_PAGE_SIZE)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(chat_lines_from_messages(&page.messages, my_user_id))
}

/// Fetch one Org message by id and convert it into a `ChatLine`.
pub async fn fetch_org_message<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    message_id: &str,
    region: &str,
    my_user_id: &str,
) -> Result<Option<ChatLine>, ProviderError> {
    let listing = ChatListing::with_transport(transport, region);
    let message = listing
        .message(conversation_id, message_id)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(chat_line_from_message(&message, my_user_id))
}

/// Fetch one Org message by id using a live `session::Session`.
pub async fn fetch_org_message_for_session(
    session: &session::Session,
    conversation_id: &str,
    message_id: &str,
    my_user_id: &str,
) -> Result<Option<ChatLine>, ProviderError> {
    let listing = ChatListing::new(session);
    let message = listing
        .message(conversation_id, message_id)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(chat_line_from_message(&message, my_user_id))
}

pub(super) fn chat_lines_from_messages(messages: &[Value], my_user_id: &str) -> Vec<ChatLine> {
    messages
        .iter()
        .rev()
        .filter_map(|message| chat_line_from_message(message, my_user_id))
        .collect()
}

pub(crate) fn chat_line_from_message(message: &Value, my_user_id: &str) -> Option<ChatLine> {
    let message_type = message
        .get("messagetype")
        .and_then(Value::as_str)
        .unwrap_or("");
    if message_type.starts_with("ThreadActivity/") || message_type.starts_with("Control/") {
        return None;
    }
    let id = message.get("id").and_then(|value| {
        value.as_str().map(str::to_owned).or_else(|| {
            value
                .as_i64()
                .map(|n| n.to_string())
                .or_else(|| value.as_u64().map(|n| n.to_string()))
        })
    })?;
    let sender_id = message
        .get("from")
        .and_then(Value::as_str)
        .and_then(|raw| raw.rsplit('/').next())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    let sender_name = message
        .get("imdisplayname")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    let raw = message.get("content").and_then(Value::as_str).unwrap_or("");
    let sent_epoch_secs = ["originalarrivaltime", "composetime"]
        .into_iter()
        .filter_map(|field| message.get(field).and_then(Value::as_str))
        .find_map(|time| chrono::DateTime::parse_from_rfc3339(time).ok())
        .map(|time| time.timestamp());
    if message_type == "Event/Call" {
        return Some(ChatLine {
            id,
            body: summarize_call_event_xml(raw),
            parts: Vec::new(),
            edited: false,
            deleted: false,
            from_self: message_from_self(message, my_user_id),
            sender_id,
            sender_name,
            sent_epoch_secs,
        });
    }
    if message_type.starts_with("Event/") {
        return None;
    }
    let trimmed = raw.trim_start();
    if trimmed.starts_with("<addmember")
        || trimmed.starts_with("<deletemember")
        || trimmed.starts_with("<topicupdate")
        || trimmed.starts_with("<roleupdate")
    {
        return None;
    }
    let split = split_message_code_blocks(raw);
    let mut parts = file_parts(message);
    let swift_cards = swift_card_parts(raw);
    let has_swift_card = !swift_cards.is_empty();
    parts.extend(card_parts(message));
    parts.extend(swift_cards);
    parts.extend(reaction_parts(message));
    parts.extend(gif_parts(raw));
    parts.extend(image_parts(raw));
    parts.extend(split.code_blocks);
    let edited = property_timestamp_set(message, "edittime");
    let deleted = property_timestamp_set(message, "deletetime");
    let body = if has_swift_card && raw.contains("cards.unsupported") {
        String::new()
    } else {
        plain_chat_body(&split.text)
    };
    Some(ChatLine {
        id,
        body,
        parts,
        edited,
        deleted,
        from_self: message_from_self(message, my_user_id),
        sender_id,
        sender_name,
        sent_epoch_secs,
    })
}

pub(super) fn summarize_call_event_xml(raw: &str) -> String {
    let is_ended = raw.contains("<ended") || raw.contains("callEnded");
    let is_meeting = raw.contains("<meetingDetails");
    let kind = if is_meeting { "Besprechung" } else { "Anruf" };
    if !is_ended {
        return format!("{kind} gestartet");
    }
    let max_secs = xml_tag_values(raw, "duration")
        .into_iter()
        .filter_map(|v| v.trim().parse::<u64>().ok())
        .max();
    match max_secs {
        Some(secs) if secs >= 3600 => {
            let h = secs / 3600;
            let m = (secs % 3600) / 60;
            format!("{kind} beendet ({h} Std. {m} Min.)")
        }
        Some(secs) if secs >= 60 => {
            let m = secs / 60;
            let s = secs % 60;
            if s > 0 {
                format!("{kind} beendet ({m} Min. {s} Sek.)")
            } else {
                format!("{kind} beendet ({m} Min.)")
            }
        }
        Some(secs) if secs > 0 => format!("{kind} beendet ({secs} Sek.)"),
        _ => format!("{kind} beendet"),
    }
}

pub(super) fn xml_tag_values<'a>(xml: &'a str, tag: &str) -> Vec<&'a str> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find(&open) {
        let after = &rest[start + open.len()..];
        let Some(end) = after.find(&close) else {
            break;
        };
        out.push(&after[..end]);
        rest = &after[end + close.len()..];
    }
    out
}

pub(super) fn plain_chat_body(text: &str) -> String {
    if text.contains('<') {
        let with_emojis = inline_emoji_img_alts(text);
        chatsvc::strip_html(&with_emojis)
    } else {
        text.to_owned()
    }
}

pub(super) fn inline_emoji_img_alts(html: &str) -> String {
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

pub(super) fn message_from_self(message: &Value, my_user_id: &str) -> bool {
    let Some(from) = message.get("from").and_then(Value::as_str) else {
        return false;
    };
    is_signed_in_mri(from, my_user_id)
        || from
            .rsplit('/')
            .next()
            .is_some_and(|tail| is_signed_in_mri(tail, my_user_id))
}

pub(super) fn property_timestamp_set(message: &Value, name: &str) -> bool {
    message
        .pointer(&format!("/properties/{name}"))
        .map(|value| match value {
            Value::String(text) => !text.is_empty() && text != "0" && text != "null",
            Value::Number(n) => n.as_i64().unwrap_or(0) > 0,
            _ => false,
        })
        .unwrap_or(false)
}

pub(super) fn property_json_array(message: &Value, name: &str) -> Vec<Value> {
    match message.pointer(&format!("/properties/{name}")) {
        Some(Value::Array(items)) => items.clone(),
        Some(Value::String(text)) => serde_json::from_str::<Vec<Value>>(text).unwrap_or_default(),
        _ => Vec::new(),
    }
}

pub(super) fn file_parts(message: &Value) -> Vec<MessagePart> {
    let files = property_json_array(message, "files");
    files
        .iter()
        .filter_map(|file| {
            let name = file
                .get("fileName")
                .or_else(|| file.get("title"))
                .and_then(Value::as_str)
                .filter(|name| !name.is_empty())?
                .to_string();
            let url = file
                .pointer("/fileInfo/fileUrl")
                .and_then(Value::as_str)
                .or_else(|| file.get("objectUrl").and_then(Value::as_str))
                .filter(|url| !url.is_empty())?
                .to_string();
            Some(MessagePart::File { name, url })
        })
        .collect()
}

pub(super) fn card_parts(message: &Value) -> Vec<MessagePart> {
    let cards = property_json_array(message, "cards");
    cards
        .iter()
        .filter_map(|card| {
            let card_id = card
                .get("cardClientId")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let content_json = match &card["content"] {
                Value::String(text) => text.clone(),
                Value::Null => return None,
                other => other.to_string(),
            };
            Some(MessagePart::AdaptiveCard {
                card_id,
                content_json,
            })
        })
        .collect()
}

pub(super) fn swift_card_parts(raw: &str) -> Vec<MessagePart> {
    let Some(at) = raw.find("<Swift") else {
        return Vec::new();
    };
    let after = &raw[at..];
    let Some(end) = after.find('>') else {
        return Vec::new();
    };
    let tag = &after[..=end];
    let Some(b64) = html_attr(tag, "b64") else {
        return Vec::new();
    };
    let Some(bytes) = decode_base64(&b64) else {
        return Vec::new();
    };
    let Ok(payload) = serde_json::from_slice::<Value>(&bytes) else {
        return Vec::new();
    };
    let attachments = payload
        .get("attachments")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    attachments
        .iter()
        .enumerate()
        .filter_map(|(idx, att)| {
            let content = att.get("content")?;
            if content.is_null() {
                return None;
            }
            let card_id = att
                .get("id")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .unwrap_or_else(|| format!("swift-{idx}"));
            let content_json = match content {
                Value::String(text) => text.clone(),
                other => other.to_string(),
            };
            Some(MessagePart::AdaptiveCard {
                card_id,
                content_json,
            })
        })
        .collect()
}

pub(crate) fn decode_base64(input: &str) -> Option<Vec<u8>> {
    fn val(byte: u8) -> Option<u8> {
        match byte {
            b'A'..=b'Z' => Some(byte - b'A'),
            b'a'..=b'z' => Some(byte - b'a' + 26),
            b'0'..=b'9' => Some(byte - b'0' + 52),
            b'+' | b'-' => Some(62),
            b'/' | b'_' => Some(63),
            _ => None,
        }
    }
    let cleaned: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let mut out = Vec::with_capacity(cleaned.len() * 3 / 4);
    let mut i = 0;
    while i < cleaned.len() {
        let a = val(*cleaned.get(i)?)?;
        let b = val(*cleaned.get(i + 1)?)?;
        out.push((a << 2) | (b >> 4));
        if let Some(&c_byte) = cleaned.get(i + 2)
            && c_byte != b'='
        {
            let c = val(c_byte)?;
            out.push((b << 4) | (c >> 2));
            if let Some(&d_byte) = cleaned.get(i + 3)
                && d_byte != b'='
            {
                let d = val(d_byte)?;
                out.push((c << 6) | d);
            }
        }
        i += 4;
    }
    Some(out)
}

pub(super) fn reaction_parts(message: &Value) -> Vec<MessagePart> {
    chatsvc::parse_message_emotions(&json!({ "messages": [message] }))
        .into_iter()
        .flat_map(|entry| entry.reactions)
        .map(|reaction| MessagePart::Reaction {
            key: reaction.key,
            user_id: reaction.user_id,
        })
        .collect()
}

pub(super) fn image_parts(body: &str) -> Vec<MessagePart> {
    const GIPHY_MARKER: &str = "itemtype=\"http://schema.skype.com/Giphy\"";
    const EMOJI_MARKER: &str = "http://schema.skype.com/Emoji";
    let mut parts = Vec::new();
    let mut rest = body;
    while let Some(at) = rest.find("<img") {
        let after = &rest[at..];
        let Some(end) = after.find('>') else {
            break;
        };
        let tag = &after[..=end];
        rest = &after[end + 1..];
        if tag.contains(GIPHY_MARKER) || tag.contains(EMOJI_MARKER) {
            continue;
        }
        let url = html_attr(tag, "src").unwrap_or_default();
        if url.is_empty() {
            continue;
        }
        let alt = html_attr(tag, "alt").unwrap_or_default();
        parts.push(MessagePart::Image { url, alt });
    }
    parts
}

pub(super) fn gif_parts(body: &str) -> Vec<MessagePart> {
    const MARKER: &str = "itemtype=\"http://schema.skype.com/Giphy\"";
    let mut parts = Vec::new();
    let mut rest = body;
    while let Some(at) = rest.find("<img") {
        let after = &rest[at..];
        let Some(end) = after.find('>') else {
            break;
        };
        let tag = &after[..=end];
        rest = &after[end + 1..];
        if !tag.contains(MARKER) {
            continue;
        }
        let url = html_attr(tag, "src").unwrap_or_default();
        if url.is_empty() {
            continue;
        }
        let title = html_attr(tag, "alt").unwrap_or_default();
        parts.push(MessagePart::Gif { url, title });
    }
    parts
}

pub(super) fn html_attr(tag: &str, name: &str) -> Option<String> {
    let key = format!("{name}=\"");
    let start = tag.find(&key)? + key.len();
    let end = tag[start..].find('"')? + start;
    Some(tag[start..end].to_string())
}

/// Graph profile photo for one user, returned as a data URL. Cached by the caller for seven days.
pub async fn fetch_org_profile_photo<T: MessageTransport>(
    transport: T,
    user_id: &str,
) -> Result<String, ProviderError> {
    let url = format!("https://graph.microsoft.com/v1.0/users/{user_id}/photos/240x240/$value");
    let answer = transport
        .send(Request::get(url))
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    if !answer.is_success() {
        return Err(ProviderError::new(format!(
            "Org-Profilbild HTTP {}",
            answer.status
        )));
    }
    let encoded = answer
        .body
        .get("contentBase64")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| ProviderError::new("Org-Profilbild ohne Inhalt"))?;
    Ok(format!("data:image/jpeg;base64,{encoded}"))
}
