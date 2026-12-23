use super::*;

/// Post plain text on an Org Conversation through chatsvc (escaped as RichText/Html).
/// Answers the server message id of the post.
pub async fn send_org_text<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    text: &str,
    display_name: &str,
    region: &str,
) -> Result<String, ProviderError> {
    let messages = Messages::with_transport(transport, region);
    let html = format_outgoing_chat_html(text);
    messages
        .post_message(
            &ConversationRef::chat(conversation_id),
            &html,
            display_name,
            &json!({}),
        )
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
}

/// Post Org text that names one person; answers the server message id. The mention list is the chatsvc JSON string.
pub async fn send_org_mention<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    text: &str,
    mention_mri: &str,
    mention_name: &str,
    display_name: &str,
    region: &str,
) -> Result<String, ProviderError> {
    let mentions = json!([{
        "@type": "http://schema.skype.com/Mention",
        "itemid": 0,
        "mri": mention_mri,
        "mentionType": "person",
        "displayName": mention_name,
    }])
    .to_string();
    let messages = Messages::with_transport(transport, region);
    messages
        .post_message(
            &ConversationRef::chat(conversation_id),
            &format_outgoing_chat_html(text),
            display_name,
            &json!({ "mentions": mentions }),
        )
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
}

/// Post an Org reply. The quote is a chatsvc `messageReference` attachment.
/// Answers the server message id, which chatsvc returns as `OriginalArrivalTime`.
pub async fn send_org_reply<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    text: &str,
    quoted_message_id: &str,
    quoted_preview: &str,
    display_name: &str,
    region: &str,
) -> Result<String, ProviderError> {
    let quote = json!({
        "messageId": quoted_message_id,
        "messagePreview": quoted_preview,
    })
    .to_string();
    let html = format!(
        "{}<attachment id=\"{quoted_message_id}\"></attachment>",
        format_outgoing_chat_html(text)
    );
    let body = json!({
        "clientmessageid": fresh_client_message_id(),
        "content": html,
        "messagetype": "RichText/Html",
        "contenttype": "text",
        "imdisplayname": display_name,
        "amsreferences": [],
        "properties": {},
        "attachments": [{
            "id": quoted_message_id,
            "contentType": "messageReference",
            "content": quote,
        }],
    });
    let url = format!(
        "https://teams.cloud.microsoft/api/chatsvc/{region}/v1/users/ME/conversations/{}/messages",
        chatsvc_path_encode(conversation_id)
    );
    let answer = transport
        .send(Request::with_body(Method::Post, url, body))
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    if !answer.is_success() {
        return Err(ProviderError::new(format!(
            "Org-Antwort HTTP {}",
            answer.status
        )));
    }
    match &answer.body["OriginalArrivalTime"] {
        Value::String(id) if !id.is_empty() => Ok(id.clone()),
        Value::Number(id) => Ok(id.to_string()),
        _ => Err(ProviderError::new("Org-Antwort ohne OriginalArrivalTime")),
    }
}

/// A new client message id per post, shaped as the engine's own send and Teams web make it:
/// two random `u32` as decimal strings, joined and cut to 19 characters.
fn fresh_client_message_id() -> String {
    use std::hash::{BuildHasher, Hasher};
    static POSTED: AtomicU64 = AtomicU64::new(0);
    let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
    hasher.write_u64(POSTED.fetch_add(1, Ordering::Relaxed));
    hasher.write_u128(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or_default(),
    );
    let random = hasher.finish();
    let mut id = format!("{}{}", (random >> 32) as u32, random as u32);
    id.truncate(19);
    id
}

pub(super) fn chatsvc_path_encode(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(byte as char);
            }
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

/// Reads through a transport that the write after it still needs.
struct Borrowed<'a, T>(&'a T);

impl<T: MessageTransport> MessageTransport for Borrowed<'_, T> {
    fn send(&self, request: Request) -> impl Future<Output = chatsvc::Result<ApiResponse>> {
        self.0.send(request)
    }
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
    let original = message["content"]
        .as_str()
        .ok_or_else(|| ProviderError::new("Nachricht nicht gelesen, nichts geschrieben"))?;
    let message_type = message["messagetype"].as_str().unwrap_or("");
    let html = edited_html(text, original, message_type);
    let messages = Messages::with_transport(transport, region);
    messages
        .edit_message(&ConversationRef::chat(conversation_id), message_id, &html)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
}

/// Soft-delete a message on an Org Conversation or Channel.
pub async fn soft_delete_org_message<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    message_id: &str,
    region: &str,
) -> Result<(), ProviderError> {
    let messages = Messages::with_transport(transport, region);
    messages
        .soft_delete_message(&ConversationRef::chat(conversation_id), message_id)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
}

/// Undo a soft-delete on an Org Conversation or Channel message.
pub async fn undo_delete_org_message<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    message_id: &str,
    region: &str,
) -> Result<(), ProviderError> {
    let messages = Messages::with_transport(transport, region);
    messages
        .undelete_message(&ConversationRef::chat(conversation_id), message_id)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
}

/// Publish or clear a typing signal on an Org Conversation or Channel.
pub async fn set_org_typing<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    active: bool,
    region: &str,
) -> Result<(), ProviderError> {
    let messages = Messages::with_transport(transport, region);
    messages
        .send_typing(&ConversationRef::chat(conversation_id), active)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
}

/// Read receipts for an Org Conversation or Channel via consumption horizons.
pub async fn org_read_receipts<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    region: &str,
) -> Result<Vec<ReadReceipt>, ProviderError> {
    let receipts = Receipts::with_transport(transport, region);
    let horizons = receipts
        .consumption_horizons(conversation_id)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(horizons
        .into_iter()
        .filter_map(|horizon| {
            let message_id = horizon.message_id?;
            Some(ReadReceipt {
                conversation_or_channel_id: conversation_id.to_string(),
                message_id,
                reader_id: strip_orgid_mri(&horizon.member_id),
            })
        })
        .collect())
}

pub(super) fn strip_orgid_mri(member_id: &str) -> String {
    member_id
        .strip_prefix("8:orgid:")
        .unwrap_or(member_id)
        .to_string()
}

/// Add a reaction on an Org Conversation or Channel message.
pub async fn add_org_reaction<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    message_id: &str,
    reaction: &str,
    region: &str,
) -> Result<(), ProviderError> {
    let key = chatsvc::reaction_key(reaction)
        .ok_or_else(|| ProviderError::new(format!("unbekannte Reaktion: {reaction}")))?;
    let messages = Messages::with_transport(transport, region);
    messages
        .set_emotion(&ConversationRef::chat(conversation_id), message_id, &key)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
}

/// Remove a reaction from an Org Conversation or Channel message.
pub async fn remove_org_reaction<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    message_id: &str,
    reaction: &str,
    region: &str,
) -> Result<(), ProviderError> {
    let keys = chatsvc::reaction_keys(reaction);
    if keys.is_empty() {
        return Err(ProviderError::new(format!(
            "unbekannte Reaktion: {reaction}"
        )));
    }
    let key_refs: Vec<&str> = keys.iter().map(String::as_str).collect();
    let messages = Messages::with_transport(transport, region);
    messages
        .unset_emotions(
            &ConversationRef::chat(conversation_id),
            message_id,
            &key_refs,
        )
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
}

/// Insert a GIF into an Org Conversation or Channel message; answers the server message id.
pub async fn send_org_gif<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    gif_url: &str,
    title: &str,
    display_name: &str,
    region: &str,
) -> Result<String, ProviderError> {
    let html = gif_html(gif_url, title);
    let messages = Messages::with_transport(transport, region);
    messages
        .post_message(
            &ConversationRef::chat(conversation_id),
            &html,
            display_name,
            &json!({}),
        )
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
}

pub(super) fn gif_html(url: &str, title: &str) -> String {
    format!(
        "<img src=\"{}\" alt=\"{}\" itemtype=\"http://schema.skype.com/Giphy\">",
        escape_plain_text(url),
        escape_attr(title)
    )
}

pub(super) fn escape_attr(text: &str) -> String {
    escape_plain_text(text).replace('"', "&quot;")
}

/// Run an Adaptive Card action on an Org Conversation or Channel message.
/// A bot failure becomes a visible `ProviderError`.
#[allow(clippy::too_many_arguments)]
pub async fn invoke_org_card_action<T: CardTransport>(
    transport: T,
    conversation_id: &str,
    message_id: &str,
    bot_id: &str,
    app_id: &str,
    action_name: &str,
    action_value_json: &str,
    display_name: &str,
    region: &str,
) -> Result<(), ProviderError> {
    let value: Value = serde_json::from_str(action_value_json)
        .map_err(|err| ProviderError::new(format!("Kartenaktion ungültig: {err}")))?;
    let actions = CardActions::with_transport(transport, region, region);
    let response = actions
        .invoke(InvokeRequest {
            bot_id: bot_id.to_string(),
            app_id: app_id.to_string(),
            name: action_name.to_string(),
            value,
            display_name: display_name.to_string(),
            server_message_id: message_id.to_string(),
            client_message_id: None,
            conversation_id: conversation_id.to_string(),
        })
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    match response {
        InvokeResponse::Failed {
            status_code,
            message,
        } => Err(ProviderError::new(format!(
            "Kartenaktion fehlgeschlagen ({status_code}): {message}"
        ))),
        _ => Ok(()),
    }
}

/// Post plain text into an Org Channel (root post).
pub async fn send_org_channel_text<T: MessageTransport>(
    transport: T,
    region: &str,
    channel_id: &str,
    text: &str,
    display_name: &str,
) -> Result<String, ProviderError> {
    let messages = Messages::with_transport(transport, region);
    let html = format_outgoing_chat_html(text);
    messages
        .post_message(
            &ConversationRef::channel_root(channel_id),
            &html,
            display_name,
            &json!({}),
        )
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
}

pub(crate) fn format_outgoing_chat_html(text: &str) -> String {
    let split = split_message_code_blocks(text);
    if split.code_blocks.is_empty() {
        return typed_lines_html(text);
    }
    let mut out = String::new();
    let trimmed = split.text.trim();
    if !trimmed.is_empty() {
        out.push_str("<p>");
        out.push_str(&typed_lines_html(trimmed));
        out.push_str("</p>");
    }
    for block in split.code_blocks {
        if let MessagePart::CodeBlock { source, language } = block {
            if let Some(lang) = language.as_deref().map(str::trim).filter(|lang| {
                !lang.is_empty()
                    && lang
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            }) {
                out.push_str(&format!(
                    "<pre class=\"language-{lang}\"><code>{}</code></pre>",
                    escape_plain_text(&source)
                ));
            } else {
                out.push_str(&format!(
                    "<pre><code>{}</code></pre>",
                    escape_plain_text(&source)
                ));
            }
        }
    }
    out
}

/// Typed text as HTML that keeps its lines: a bare line feed is only a space there.
pub(crate) fn typed_lines_html(text: &str) -> String {
    escape_plain_text(&text.replace("\r\n", "\n")).replace('\n', "<br>")
}

pub(super) fn escape_plain_text(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Create a **ScheduledMessage** on an Org **Conversation** or **Channel**.
/// Teams stores `send_at`; the Hub does not run a send clock.
pub async fn create_org_scheduled_message<T: MessageTransport>(
    transport: T,
    account_id: &AccountId,
    conversation_or_channel_id: &str,
    text: &str,
    send_at_epoch_secs: i64,
    display_name: &str,
    region: &str,
) -> Result<ScheduledMessage, ProviderError> {
    let send_at = DateTime::<Utc>::from_timestamp(send_at_epoch_secs, 0)
        .ok_or_else(|| ProviderError::new("ungültige ScheduledMessage-Uhrzeit"))?;
    let html = format_outgoing_chat_html(text);
    let draft = ScheduledDrafts::with_transport(transport, region)
        .create(conversation_or_channel_id, &html, send_at, display_name)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(ScheduledMessage {
        id: draft.id,
        account_id: account_id.clone(),
        conversation_or_channel_id: conversation_or_channel_id.to_string(),
        body: text.to_string(),
        send_at_epoch_secs,
    })
}

/// Cancel a **ScheduledMessage** before Teams sends it.
pub async fn cancel_org_scheduled_message<T: MessageTransport>(
    transport: T,
    scheduled_message_id: &str,
    region: &str,
) -> Result<(), ProviderError> {
    ScheduledDrafts::with_transport(transport, region)
        .cancel(scheduled_message_id)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
}

/// Mark an Org Conversation read by writing the chatsvc consumption horizon.
pub async fn mark_org_read<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    last_arrival_ms: i64,
    region: &str,
) -> Result<(), ProviderError> {
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or(last_arrival_ms);
    // Same shape as chatsvc::read_horizon::read_up_to: arrival;now;0
    let horizon = format!("{last_arrival_ms};{now_ms};0");
    Conversations::with_transport(transport, region)
        .set_read_horizon(conversation_id, &horizon)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))
}

#[derive(Clone)]
pub(super) struct SessionPageTransport {
    pub(super) session: session::Session,
}

impl MessageTransport for SessionPageTransport {
    async fn send(&self, request: Request) -> chatsvc::Result<ApiResponse> {
        if request.url.starts_with("https://graph.microsoft.com/") {
            return CsaTransport::send(
                &chatsvc::pins::SessionTransport::with_scope(
                    &self.session,
                    Scope::graph("User.ReadBasic.All"),
                ),
                request,
            )
            .await;
        }
        if request.url.contains("/api/csa/") {
            return CsaTransport::send(
                &chatsvc::pins::SessionTransport::new(&self.session),
                request,
            )
            .await;
        }
        if request.url.contains("/api/mt/") {
            return CsaTransport::send(
                &chatsvc::pins::SessionTransport::with_scope(
                    &self.session,
                    Scope::new(SPACES, "user_impersonation"),
                ),
                request,
            )
            .await;
        }
        chatsvc::messages::SessionMessageTransport::new(&self.session)
            .send(request)
            .await
    }
}

pub(super) struct AsCsa<T>(pub(super) T);

impl<T: MessageTransport + Sync> CsaTransport for AsCsa<T> {
    async fn send(&self, request: Request) -> chatsvc::Result<ApiResponse> {
        MessageTransport::send(&self.0, request).await
    }
}

pub(super) async fn enrich_missing_titles<T>(
    transport: T,
    region: &str,
    summaries: &mut [ConversationSummary],
    my_user_id: &str,
) -> Result<(), ProviderError>
where
    T: MessageTransport + Clone + Sync,
{
    let untitled: Vec<String> = summaries
        .iter()
        .filter(|summary| summary.title.trim().is_empty())
        .map(|summary| summary.id.clone())
        .collect();
    if untitled.is_empty() {
        return Ok(());
    }
    let listing = ChatListing::with_transport(transport.clone(), region);
    let mut profile_ids = Vec::new();
    let mut peers_by_chat = HashMap::new();
    for id in untitled {
        let thread = listing
            .thread(&id)
            .await
            .map_err(|err| ProviderError::new(err.to_string()))?;
        let peers = other_member_ids(&thread, my_user_id);
        for peer in &peers {
            if !profile_ids.contains(peer) {
                profile_ids.push(peer.clone());
            }
        }
        peers_by_chat.insert(id, peers);
    }
    if profile_ids.is_empty() {
        return Ok(());
    }
    let (org_ids, full_mris): (Vec<String>, Vec<String>) =
        profile_ids.into_iter().partition(|id| !id.contains(':'));
    let mut profiles = Vec::new();
    if !org_ids.is_empty() {
        let user_profiles = UserProfiles::with_transport(AsCsa(transport.clone()), region);
        let found = user_profiles
            .fetch(&org_ids)
            .await
            .map_err(|err| ProviderError::new(err.to_string()))?;
        let found_ids: HashSet<String> = found.iter().map(|p| p.user_id.clone()).collect();
        profiles.extend(found);
        let missing_org_ids: Vec<String> = org_ids
            .iter()
            .filter(|id| !found_ids.contains(*id))
            .cloned()
            .collect();
        if !missing_org_ids.is_empty() {
            match user_profiles.fetch_federated(&missing_org_ids).await {
                Ok(federated) => profiles.extend(federated),
                Err(_) if missing_org_ids.len() > 1 => {
                    for org_id in &missing_org_ids {
                        if let Ok(federated) = user_profiles
                            .fetch_federated(std::slice::from_ref(org_id))
                            .await
                        {
                            profiles.extend(federated);
                        }
                    }
                }
                Err(_) => {}
            }
        }
    }
    let mut live_mris = Vec::new();
    let mut bot_ids = Vec::new();
    for id in full_mris {
        if id.starts_with("8:live:") {
            live_mris.push(id);
        } else if let Some(bot_id) = id.strip_prefix("28:").filter(|s| !s.is_empty()) {
            bot_ids.push(bot_id.to_owned());
        }
    }
    if !live_mris.is_empty() {
        profiles.extend(fetch_profiles_by_mri(transport.clone(), region, &live_mris).await?);
    }
    let mut names: HashMap<String, String> = HashMap::new();
    let mut emails: HashMap<String, String> = HashMap::new();
    if !bot_ids.is_empty()
        && let Ok(bots) = chatsvc::BotProfiles::with_transport(AsCsa(transport), region)
            .fetch(&bot_ids)
            .await
    {
        for bot in bots {
            if !bot.display_name.trim().is_empty() {
                names.insert(format!("28:{}", bot.bot_id), bot.display_name);
            }
        }
    }
    for profile in profiles {
        if let Some(email) = profile.email.filter(|email| email.contains('@')) {
            emails.insert(profile.user_id.clone(), email);
        }
        if let Some(name) = profile.display_name.filter(|name| !name.trim().is_empty()) {
            names.insert(profile.user_id, name);
        }
    }
    for summary in summaries.iter_mut() {
        let Some(peers) = peers_by_chat.get(&summary.id) else {
            continue;
        };
        if summary.kind == ConversationKind::Direct
            && let Some(peer) = peers.first()
        {
            if summary.direct_participant_id.is_none() {
                summary.direct_participant_id = Some(participant_presence_key(peer));
            }
            if summary.direct_participant_email.is_none() {
                summary.direct_participant_email = emails.get(peer).cloned();
            }
        }
        if !summary.title.trim().is_empty() {
            continue;
        }
        let title = peers
            .iter()
            .filter_map(|peer| names.get(peer))
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        if !title.is_empty() {
            summary.title = title;
        }
    }
    Ok(())
}

pub(super) fn other_member_ids(thread: &Value, my_user_id: &str) -> Vec<String> {
    thread
        .get("members")
        .and_then(Value::as_array)
        .map(|members| {
            members
                .iter()
                .filter_map(|member| {
                    let mri = member
                        .get("id")
                        .and_then(Value::as_str)
                        .filter(|mri| !mri.is_empty())?;
                    if is_signed_in_mri(mri, my_user_id) {
                        return None;
                    }
                    Some(profile_key(mri))
                })
                .collect()
        })
        .unwrap_or_default()
}

pub(super) async fn enrich_direct_emails<T>(
    transport: T,
    region: &str,
    rows: &[Value],
    summaries: &mut [ConversationSummary],
    my_user_id: &str,
) -> Result<(), ProviderError>
where
    T: MessageTransport + Clone + Sync,
{
    let mut org_ids = Vec::new();
    let mut live_mris = Vec::new();
    for row in rows {
        let Some(mri) = direct_peer_mri(row, my_user_id).or_else(|| {
            row.get("id")
                .and_then(Value::as_str)
                .and_then(|id| peer_id_from_roster(id, my_user_id))
        }) else {
            continue;
        };
        if mri.starts_with("8:live:") {
            if !live_mris.contains(&mri) {
                live_mris.push(mri);
            }
        } else {
            let id = object_id_from_mri(&mri);
            if !org_ids.contains(&id) {
                org_ids.push(id);
            }
        }
    }
    if org_ids.is_empty() && live_mris.is_empty() {
        return Ok(());
    }
    let mut profiles = Vec::new();
    if !org_ids.is_empty() {
        profiles.extend(
            UserProfiles::with_transport(AsCsa(transport.clone()), region)
                .fetch(&org_ids)
                .await
                .map_err(|err| ProviderError::new(err.to_string()))?,
        );
    }
    if !live_mris.is_empty() {
        profiles.extend(fetch_profiles_by_mri(transport, region, &live_mris).await?);
    }
    let mut emails: HashMap<String, String> = HashMap::new();
    let mut names: HashMap<String, String> = HashMap::new();
    for profile in profiles {
        if let Some(email) = profile.email.filter(|email| email.contains('@')) {
            emails.insert(profile.user_id.clone(), email);
        }
        if let Some(name) = profile.display_name.filter(|name| !name.trim().is_empty()) {
            names.insert(profile.user_id, name);
        }
    }
    for summary in summaries.iter_mut() {
        if summary.kind != ConversationKind::Direct {
            continue;
        }
        let Some(row) = rows
            .iter()
            .find(|row| row["id"].as_str() == Some(summary.id.as_str()))
        else {
            continue;
        };
        let peer_mri = direct_peer_mri(row, my_user_id);
        let roster_id = peer_id_from_roster(&summary.id, my_user_id);
        summary.direct_participant_id = peer_mri
            .as_deref()
            .map(participant_presence_key)
            .or_else(|| roster_id.clone());
        let lookup_key = peer_mri
            .map(|mri| {
                if mri.starts_with("8:live:") {
                    mri
                } else {
                    object_id_from_mri(&mri)
                }
            })
            .or(roster_id);
        if let Some(key) = lookup_key {
            summary.direct_participant_email = emails.get(&key).cloned();
            if summary.title.trim().is_empty()
                && let Some(name) = names.get(&key)
            {
                summary.title = name.clone();
            }
        }
    }
    Ok(())
}

pub(super) fn direct_peer_mri(row: &Value, my_user_id: &str) -> Option<String> {
    if conversation_kind(row) != Some(ConversationKind::Direct) {
        return None;
    }
    let members = row.get("members")?.as_array()?;
    members.iter().find_map(|member| {
        let mri = member
            .get("id")
            .and_then(Value::as_str)
            .or_else(|| member.get("mri").and_then(Value::as_str))
            .filter(|mri| !mri.is_empty())?;
        if is_signed_in_mri(mri, my_user_id) {
            return None;
        }
        Some(mri.to_owned())
    })
}

pub(super) fn is_signed_in_mri(mri: &str, my_user_id: &str) -> bool {
    let mine = my_user_id.trim();
    !mine.is_empty() && (mri == mine || object_id_from_mri(mri) == object_id_from_mri(mine))
}

pub(super) fn profile_key(mri: &str) -> String {
    mri.strip_prefix("8:orgid:")
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| mri.to_owned())
}

pub(super) async fn fetch_profiles_by_mri<T: MessageTransport + Sync>(
    transport: T,
    region: &str,
    mris: &[String],
) -> Result<Vec<chatsvc::UserProfile>, ProviderError> {
    let url = format!(
        "https://teams.cloud.microsoft/api/mt/{region}/beta/users/fetchTflConsumers?edEnabled=true&includeDisabledAccounts=false"
    );
    let mut profiles = Vec::new();
    for chunk in mris.chunks(100) {
        let mut request = Request::with_body(Method::Post, url.clone(), json!(chunk));
        request.headers = vec![
            ("x-ms-client-type".to_owned(), "web".to_owned()),
            (
                "x-ms-client-version".to_owned(),
                "1415/26010100000".to_owned(),
            ),
            ("Accept".to_owned(), "application/json".to_owned()),
        ];
        let answer = transport
            .send(request)
            .await
            .map_err(|err| ProviderError::new(err.to_string()))?;
        if answer.is_success() {
            let body = answer.body.get("resolvedUsers").unwrap_or(&answer.body);
            profiles.extend(chatsvc::user_profiles::parse_user_profiles(body));
        } else if chunk.len() > 1 {
            for mri in chunk {
                let mut single = Request::with_body(Method::Post, url.clone(), json!([mri]));
                single.headers = vec![
                    ("x-ms-client-type".to_owned(), "web".to_owned()),
                    (
                        "x-ms-client-version".to_owned(),
                        "1415/26010100000".to_owned(),
                    ),
                    ("Accept".to_owned(), "application/json".to_owned()),
                ];
                if let Ok(single_answer) = transport.send(single).await
                    && single_answer.is_success()
                {
                    let body = single_answer
                        .body
                        .get("resolvedUsers")
                        .unwrap_or(&single_answer.body);
                    profiles.extend(chatsvc::user_profiles::parse_user_profiles(body));
                }
            }
        }
    }
    Ok(profiles)
}

pub(super) fn peer_id_from_roster(conversation_id: &str, my_user_id: &str) -> Option<String> {
    let roster = conversation_id.strip_prefix("19:")?.split('@').next()?;
    let (left, right) = roster.split_once('_')?;
    if right.contains('_') {
        return None;
    }
    let mine = object_id_from_mri(my_user_id);
    let peer = if left == mine || left == my_user_id || left == "me" {
        right
    } else if right == mine || right == my_user_id || right == "me" {
        left
    } else {
        return None;
    };
    (!peer.is_empty() && peer != "me").then(|| peer.to_owned())
}

pub(super) fn participant_presence_key(mri: &str) -> String {
    if mri.starts_with("8:live:") {
        mri.to_owned()
    } else {
        object_id_from_mri(mri)
    }
}

pub(super) fn object_id_from_mri(mri: &str) -> String {
    mri.strip_prefix("8:orgid:")
        .or_else(|| mri.strip_prefix("8:live:"))
        .filter(|id| !id.is_empty())
        .unwrap_or(mri)
        .to_owned()
}

pub(crate) fn last_message_epochs(rows: &[Value]) -> impl Iterator<Item = (String, i64)> + '_ {
    rows.iter().filter_map(|row| {
        let id = row.get("id")?.as_str()?;
        let arrived = row
            .pointer("/lastMessage/originalarrivaltime")
            .or_else(|| row.pointer("/lastMessage/originalArrivalTime"))?
            .as_str()?;
        let arrived = DateTime::parse_from_rfc3339(arrived).ok()?;
        Some((id.to_owned(), arrived.timestamp()))
    })
}

/// Teams hides a chat with `threadProperties.hidden` / `properties.hidden`, or with
/// `unpinnedTime` / `historyHiddenTime` until a newer message arrives. «Chat löschen»
/// stamps `clearHistoryTime` the same way (ADR-0033). `isHidden` is the older shape.
pub(super) fn conversation_row_is_hidden(row: &Value) -> bool {
    if row.get("isHidden").and_then(Value::as_bool) == Some(true) {
        return true;
    }
    if hidden_property_flag(row) == Some(true) {
        return true;
    }
    let hidden_at = [
        "/properties/unpinnedTime",
        "/properties/historyHiddenTime",
        "/properties/clearHistoryTime",
    ]
    .into_iter()
    .filter_map(|path| row.pointer(path))
    .filter_map(|value| value.as_i64().or_else(|| value.as_str()?.parse().ok()))
    .filter(|millis| *millis > 0)
    .max();
    let Some(hidden_at) = hidden_at else {
        return false;
    };
    let last_ms = row
        .pointer("/lastMessage/originalarrivaltime")
        .or_else(|| row.pointer("/lastMessage/originalArrivalTime"))
        .and_then(Value::as_str)
        .and_then(|time| DateTime::parse_from_rfc3339(time).ok())
        .map(|time| time.timestamp_millis());
    match last_ms {
        Some(last) => last <= hidden_at,
        None => true,
    }
}

fn hidden_property_flag(row: &Value) -> Option<bool> {
    let flags: Vec<bool> = [
        row.pointer("/properties/hidden"),
        row.pointer("/threadProperties/hidden"),
    ]
    .into_iter()
    .flatten()
    .filter_map(|value| match value {
        Value::Bool(flag) => Some(*flag),
        Value::String(text) => text.parse().ok(),
        _ => None,
    })
    .collect();
    if flags.contains(&true) {
        Some(true)
    } else {
        flags.first().copied()
    }
}

pub(super) fn list_flags_from_rows(rows: &[Value]) -> HashMap<String, ConversationListFlags> {
    rows.iter()
        .filter_map(|row| {
            let id = row["id"].as_str()?.to_owned();
            let pinned =
                row.pointer("/properties/favorite").and_then(Value::as_str) == Some("true");
            let muted = row.pointer("/properties/alerts").and_then(Value::as_str) == Some("off");
            let hidden = conversation_row_is_hidden(row);
            Some((
                id,
                ConversationListFlags {
                    pinned,
                    muted,
                    hidden,
                },
            ))
        })
        .collect()
}

pub(super) fn summaries_from_conversations(
    rows: &[Value],
    account_id: &AccountId,
    context: ContextKind,
    my_user_id: &str,
) -> Vec<ConversationSummary> {
    rows.iter()
        .filter_map(|row| summary_from_conversation(row, account_id, context, my_user_id))
        .collect()
}

fn conversation_is_empty(row: &Value) -> bool {
    match row.pointer("/properties/isemptyconversation") {
        Some(Value::Bool(flag)) => *flag,
        Some(Value::String(text)) => text.eq_ignore_ascii_case("true"),
        _ => false,
    }
}

/// `lastleaveat` is the millis when this Account left the thread.
fn user_has_left(row: &Value) -> bool {
    let Some(value) = row.pointer("/threadProperties/lastleaveat") else {
        return false;
    };
    value
        .as_i64()
        .or_else(|| value.as_str().and_then(|text| text.parse().ok()))
        .is_some_and(|millis| millis > 0)
}

pub(super) fn summary_from_conversation(
    row: &Value,
    account_id: &AccountId,
    context: ContextKind,
    my_user_id: &str,
) -> Option<ConversationSummary> {
    let id = row["id"].as_str()?.to_string();
    let kind = conversation_kind(row)?;
    if !kind.is_stored() || user_has_left(row) {
        return None;
    }
    // The Teams web client lists no chat nobody wrote in, of any kind (ADR-0033).
    if conversation_is_empty(row) {
        return None;
    }
    let title = topic_title(row);
    let latest_line = latest_line(row);
    let unread_count = unread_count(row, my_user_id);
    Some(ConversationSummary {
        id,
        account_id: account_id.clone(),
        context,
        kind,
        title,
        unread_count,
        latest_line,
        latest_from_self: last_message_from_self(row, my_user_id),
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    })
}

pub(super) fn channel_summaries_from_conversations(
    rows: &[Value],
    account_id: &AccountId,
) -> Vec<ChannelSummary> {
    rows.iter()
        .filter_map(|row| channel_summary_from_conversation(row, account_id))
        .collect()
}

pub(super) fn channel_summary_from_conversation(
    row: &Value,
    account_id: &AccountId,
) -> Option<ChannelSummary> {
    let id = row["id"].as_str()?.to_string();
    let kind = conversation_kind(row)?;
    if kind != ConversationKind::Channel {
        return None;
    }
    Some(ChannelSummary {
        id,
        account_id: account_id.clone(),
        title: topic_title(row),
        unread_count: unread_count(row, ""),
        latest_line: latest_line(row),
        team_id: org_photos::row_channel_team_id(row),
        image: None,
    })
}

pub(super) fn last_message_from_self(row: &Value, my_user_id: &str) -> bool {
    if row["isLastMessageFromMe"].as_bool() == Some(true) {
        return true;
    }
    let from = row["lastMessage"]["from"].as_str().unwrap_or("");
    !my_user_id.is_empty()
        && (from == my_user_id || object_id_from_mri(from) == object_id_from_mri(my_user_id))
}

pub(super) fn topic_title(row: &Value) -> String {
    if let Some(topic) = row["threadProperties"]["topic"]
        .as_str()
        .filter(|topic| !topic.trim().is_empty())
    {
        return topic.to_string();
    }
    // A Direct is named for the other Participant, never for whoever sent last.
    if conversation_kind(row) == Some(ConversationKind::Direct) {
        return String::new();
    }
    row["lastMessage"]["imdisplayname"]
        .as_str()
        .unwrap_or("")
        .to_string()
}

pub(super) fn latest_line(row: &Value) -> String {
    let message_type = row["lastMessage"]["messagetype"].as_str().unwrap_or("");
    if message_type.starts_with("ThreadActivity/") || message_type.starts_with("Control/") {
        return String::new();
    }
    let content = row["lastMessage"]["content"].as_str().unwrap_or("");
    readable_latest_line(content, message_type)
}

pub(super) fn unread_count(row: &Value, my_user_id: &str) -> u32 {
    if let Some(count) = row["properties"]["alerts"]
        .as_str()
        .and_then(|raw| raw.parse().ok())
        .or_else(|| row["properties"]["alerts"].as_u64().map(|n| n as u32))
    {
        return count;
    }
    let props = &row["properties"];
    if props["consumptionhorizon"].is_string() || props["consumptionHorizonBookmark"].is_string() {
        let mine = object_id_from_mri(my_user_id);
        return u32::from(chatsvc::ReadHorizon::from_conversation(row).is_unread(&mine));
    }
    0
}

pub(super) fn conversation_kind(row: &Value) -> Option<ConversationKind> {
    let id = row["id"].as_str().unwrap_or("");
    if id.ends_with("@unq.gbl.spaces") {
        return Some(ConversationKind::Direct);
    }
    let thread = &row["threadProperties"];
    match thread["productThreadType"].as_str() {
        Some("OneToOneChat") => Some(ConversationKind::Direct),
        Some("Meeting") => Some(ConversationKind::MeetingChat),
        Some("Chat") => Some(ConversationKind::Group),
        Some("Bot") => Some(ConversationKind::Bot),
        Some(_) => None,
        None => match thread["threadType"].as_str() {
            Some("chat") if id.starts_with("19:") => Some(ConversationKind::Group),
            Some("meeting") => Some(ConversationKind::MeetingChat),
            Some("topic" | "space") => Some(ConversationKind::Channel),
            _ => None,
        },
    }
}
