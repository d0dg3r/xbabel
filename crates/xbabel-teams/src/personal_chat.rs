//! Personal Conversation list / history / send via chatsvc page-fetch on `teams.live.com`.
//! Unresearched Personal surfaces fail openly through [`personal_not_researched`].

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use chatsvc::messages::{ConversationRef, MessageTransport, Messages};
use chatsvc::personal::{
    PEOPLE_SEARCH_USERS, PersonalCookieTransport, PersonalOperation, PersonalProtocol,
    fetch_messages, fetch_updates,
};
use serde_json::{Value, json};
use session::{Method, Request};
use xbabel_core::{
    AccountId, ChannelSummary, ChatLine, ChatProvider, ContextKind, ConversationKind,
    ConversationSummary, DirectoryPerson, Participant, PresenceProvider, PresenceStatus,
    ProviderError, ProviderErrorKind, ReadReceipt, ScheduledMessage, SessionHealth, TypingHint,
};

use crate::org_chat::{chat_line_from_message, last_message_epochs, run_on_runtime};

/// Live Personal `teams.live.com` page-fetch seam for [`TeamsPersonalLibraryChat`].
pub trait PersonalLivePageFetchTransport: Send + Sync {
    fn search_directory_people(
        &self,
        runtime: &tokio::runtime::Handle,
        account_id: &AccountId,
        query: &str,
    ) -> Result<Vec<DirectoryPerson>, ProviderError>;

    fn list_conversations(
        &self,
        runtime: &tokio::runtime::Handle,
        account_id: &AccountId,
        signed_in_mri: &str,
    ) -> Result<PersonalConversationListing, ProviderError>;

    fn latest_messages(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
    ) -> Result<Vec<ChatLine>, ProviderError>;

    fn send_text(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
        text: &str,
        display_name: &str,
    ) -> Result<String, ProviderError>;

    fn lookup_participant_presence(
        &self,
        _runtime: &tokio::runtime::Handle,
        _participant_id: &str,
    ) -> Result<PresenceStatus, ProviderError> {
        Err(personal_not_researched(PersonalOperation::Presence))
    }

    fn fetch_media_bytes(
        &self,
        _runtime: &tokio::runtime::Handle,
        _url: &str,
    ) -> Result<Vec<u8>, ProviderError> {
        Err(ProviderError::unsupported("fetch_media_bytes"))
    }
}

/// Live Personal page-fetch transport wrapping any `chatsvc::messages::MessageTransport`.
pub struct PersonalChatsvcPageFetchTransport<T> {
    transport: T,
}

impl<T> PersonalChatsvcPageFetchTransport<T> {
    pub fn new(transport: T) -> Self {
        Self { transport }
    }
}

impl<T> PersonalLivePageFetchTransport for PersonalChatsvcPageFetchTransport<T>
where
    T: MessageTransport + Clone + Send + Sync + 'static,
{
    fn search_directory_people(
        &self,
        runtime: &tokio::runtime::Handle,
        account_id: &AccountId,
        query: &str,
    ) -> Result<Vec<DirectoryPerson>, ProviderError> {
        let transport = self.transport.clone();
        let account_id = account_id.clone();
        let query = query.to_owned();
        run_on_runtime(runtime, move || async move {
            search_personal_directory_people(transport, &account_id, &query).await
        })
    }

    fn list_conversations(
        &self,
        runtime: &tokio::runtime::Handle,
        account_id: &AccountId,
        signed_in_mri: &str,
    ) -> Result<PersonalConversationListing, ProviderError> {
        let transport = self.transport.clone();
        let account_id = account_id.clone();
        let signed_in_mri = signed_in_mri.to_owned();
        run_on_runtime(runtime, move || async move {
            list_personal_conversation_listing(transport, &account_id, &signed_in_mri).await
        })
    }

    fn latest_messages(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
    ) -> Result<Vec<ChatLine>, ProviderError> {
        let transport = self.transport.clone();
        let conversation_id = conversation_id.to_owned();
        run_on_runtime(runtime, move || async move {
            latest_personal_messages(transport, &conversation_id).await
        })
    }

    fn send_text(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
        text: &str,
        display_name: &str,
    ) -> Result<String, ProviderError> {
        let transport = self.transport.clone();
        let conversation_id = conversation_id.to_owned();
        let text = text.to_owned();
        let display_name = display_name.to_owned();
        run_on_runtime(runtime, move || async move {
            send_personal_text(transport, &conversation_id, &text, &display_name).await
        })
    }
}

/// Live Personal `teams.live.com` page-fetch transport backed by a live `session::Session`.
pub struct PersonalSessionPageFetchTransport {
    session: session::Session,
}

impl PersonalSessionPageFetchTransport {
    pub fn new(session: session::Session) -> Self {
        Self { session }
    }
}

impl PersonalLivePageFetchTransport for PersonalSessionPageFetchTransport {
    fn search_directory_people(
        &self,
        runtime: &tokio::runtime::Handle,
        account_id: &AccountId,
        query: &str,
    ) -> Result<Vec<DirectoryPerson>, ProviderError> {
        let session = self.session.clone();
        let account_id = account_id.clone();
        let query = query.to_owned();
        run_on_runtime(runtime, move || async move {
            search_personal_directory_people(
                PersonalCookieTransport::new(&session),
                &account_id,
                &query,
            )
            .await
        })
    }

    fn list_conversations(
        &self,
        runtime: &tokio::runtime::Handle,
        account_id: &AccountId,
        signed_in_mri: &str,
    ) -> Result<PersonalConversationListing, ProviderError> {
        let session = self.session.clone();
        let account_id = account_id.clone();
        let signed_in_mri = signed_in_mri.to_owned();
        run_on_runtime(runtime, move || async move {
            list_personal_conversation_listing(
                PersonalCookieTransport::new(&session),
                &account_id,
                &signed_in_mri,
            )
            .await
        })
    }

    fn latest_messages(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
    ) -> Result<Vec<ChatLine>, ProviderError> {
        let session = self.session.clone();
        let conversation_id = conversation_id.to_owned();
        run_on_runtime(runtime, move || async move {
            latest_personal_messages(PersonalCookieTransport::new(&session), &conversation_id).await
        })
    }

    fn send_text(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
        text: &str,
        display_name: &str,
    ) -> Result<String, ProviderError> {
        let session = self.session.clone();
        let conversation_id = conversation_id.to_owned();
        let text = text.to_owned();
        let display_name = display_name.to_owned();
        run_on_runtime(runtime, move || async move {
            send_personal_text(
                PersonalCookieTransport::new(&session),
                &conversation_id,
                &text,
                &display_name,
            )
            .await
        })
    }

    fn lookup_participant_presence(
        &self,
        runtime: &tokio::runtime::Handle,
        participant_id: &str,
    ) -> Result<PresenceStatus, ProviderError> {
        let session = self.session.clone();
        let participant_id = participant_id.to_owned();
        run_on_runtime(runtime, move || async move {
            let status = chatsvc::PresenceService::with_transport(
                chatsvc::cards::SessionCardTransport::new(&session),
            )
            .status(&participant_id)
            .await
            .map_err(|err| ProviderError::new(err.to_string()))?;
            crate::org_presence::map_service_presence(
                &status.availability,
                status.activity.as_deref(),
            )
            .ok_or_else(|| ProviderError::new("unbekannte Presence-Antwort"))
        })
    }

    fn fetch_media_bytes(
        &self,
        runtime: &tokio::runtime::Handle,
        url: &str,
    ) -> Result<Vec<u8>, ProviderError> {
        let session = self.session.clone();
        let url = url.to_owned();
        run_on_runtime(runtime, move || async move {
            crate::org_chat::fetch_session_media_bytes(&session, session::App::Personal, &url).await
        })
    }
}

#[derive(Clone)]
struct PersonalLivePageFetchHandle {
    runtime: tokio::runtime::Handle,
    transport: Arc<dyn PersonalLivePageFetchTransport>,
}

impl std::fmt::Debug for PersonalLivePageFetchHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PersonalLivePageFetchHandle")
            .finish_non_exhaustive()
    }
}

/// Opening a Personal **DirectoryPerson** starts a 1:1 **Conversation** with a **Participant**.
/// Personal create-thread is not researched; the Hub uses the deterministic unique-roster id.
pub fn open_personal_directory_person(
    person: &DirectoryPerson,
    my_user_id: &str,
) -> Result<(ConversationSummary, Participant), ProviderError> {
    let conversation_id = direct_conversation_id(my_user_id, &person.id);
    let participant = Participant {
        id: person.id.clone(),
        display_name: person.display_name.clone(),
        email: person.email.clone(),
    };
    let conversation = ConversationSummary {
        id: conversation_id,
        account_id: person.account_id.clone(),
        context: ContextKind::Personal,
        kind: ConversationKind::Direct,
        title: person.display_name.clone(),
        unread_count: 0,
        latest_line: String::new(),
        latest_from_self: false,
        presence: None,
        direct_participant_email: None,
        direct_participant_id: None,
    };
    Ok((conversation, participant))
}

fn direct_conversation_id(me: &str, peer: &str) -> String {
    let mut pair = [me, peer];
    pair.sort();
    format!("19:{}_{}@unq.gbl.spaces", pair[0], pair[1])
}

/// Search Personal people on `teams.live.com` and map hits to **DirectoryPerson**.
pub async fn search_personal_directory_people<T: MessageTransport>(
    transport: T,
    account_id: &AccountId,
    query: &str,
) -> Result<Vec<DirectoryPerson>, ProviderError> {
    PersonalProtocol::new()
        .ensure_researched(PersonalOperation::SearchPeople)
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let query = query.trim();
    if query.is_empty() {
        return Ok(Vec::new());
    }
    let body = if query.contains('@') {
        json!({ "emails": [query], "phones": [] })
    } else {
        json!({ "searchKeyword": query })
    };
    let answer = transport
        .send(Request::with_body(
            Method::Post,
            PEOPLE_SEARCH_USERS.to_owned(),
            body,
        ))
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    if !answer.is_success() {
        return Err(ProviderError::new(format!(
            "Personal people search failed (HTTP {})",
            answer.status
        )));
    }
    Ok(directory_people_from_personal_search(
        &answer.body,
        account_id,
    ))
}

fn directory_people_from_personal_search(
    body: &Value,
    account_id: &AccountId,
) -> Vec<DirectoryPerson> {
    let mut people = Vec::new();
    let Some(map) = body.as_object() else {
        return people;
    };
    for (key, entry) in map {
        let profiles = entry
            .get("userProfiles")
            .and_then(Value::as_array)
            .into_iter()
            .flatten();
        for profile in profiles {
            if let Some(person) = directory_person_from_personal_profile(profile, account_id) {
                people.push(person);
            }
        }
        if people.is_empty()
            && entry.get("status").and_then(Value::as_str) == Some("Success")
            && key.contains('@')
        {
            people.push(DirectoryPerson {
                id: key.to_owned(),
                account_id: account_id.clone(),
                display_name: key.to_owned(),
                email: Some(key.to_owned()),
            });
        }
    }
    people
}

fn directory_person_from_personal_profile(
    profile: &Value,
    account_id: &AccountId,
) -> Option<DirectoryPerson> {
    let mri = profile.get("mri").and_then(Value::as_str)?;
    let id = mri.rsplit(':').next().unwrap_or(mri);
    if id.is_empty() {
        return None;
    }
    let display_name = profile
        .get("displayName")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .or_else(|| {
            profile
                .get("email")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|email| !email.is_empty())
        })?
        .to_owned();
    Some(DirectoryPerson {
        id: id.to_owned(),
        account_id: account_id.clone(),
        display_name,
        email: profile
            .get("email")
            .or_else(|| profile.get("userPrincipalName"))
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|email| !email.is_empty())
            .map(str::to_owned),
    })
}

/// Personal CSA Conversations plus when each one last received a message.
pub struct PersonalConversationListing {
    pub conversations: Vec<ConversationSummary>,
    pub last_message_epochs: HashMap<String, i64>,
}

/// Fetch Personal CSA updates and map stored Conversation kinds to Hub summaries.
pub async fn list_personal_conversations<T: MessageTransport>(
    transport: T,
    account_id: &AccountId,
    signed_in_mri: &str,
) -> Result<Vec<ConversationSummary>, ProviderError> {
    list_personal_conversation_listing(transport, account_id, signed_in_mri)
        .await
        .map(|listing| listing.conversations)
}

async fn list_personal_conversation_listing<T: MessageTransport>(
    transport: T,
    account_id: &AccountId,
    signed_in_mri: &str,
) -> Result<PersonalConversationListing, ProviderError> {
    PersonalProtocol::new()
        .ensure_researched(PersonalOperation::ListConversations)
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let updates = fetch_updates(&transport)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let rows = updates
        .get("chats")
        .and_then(Value::as_array)
        .map(|rows| rows.as_slice())
        .unwrap_or(&[]);
    let mut conversations = summaries_from_csa_chats(rows, account_id, signed_in_mri);
    enrich_personal_missing_titles(&transport, &mut conversations).await;
    Ok(PersonalConversationListing {
        conversations,
        last_message_epochs: last_message_epochs(rows).collect(),
    })
}

async fn enrich_personal_missing_titles<T: MessageTransport>(
    transport: &T,
    summaries: &mut [ConversationSummary],
) {
    let mut lookup_keys: Vec<String> = Vec::new();
    for summary in summaries.iter() {
        if summary.kind != ConversationKind::Direct || !summary.title.trim().is_empty() {
            continue;
        }
        let Some(pid) = summary.direct_participant_id.as_deref() else {
            continue;
        };
        let key = personal_short_profile_key(pid);
        if !key.is_empty() && !lookup_keys.contains(&key) {
            lookup_keys.push(key);
        }
    }
    if lookup_keys.is_empty() {
        return;
    }
    let url = "https://teams.live.com/api/mt/beta/users/fetchShortProfile?isMailAddress=false&enableGuest=true&skypeTeamsInfo=true&canBeSmtpAddress=false&includeIBBarredUsers=false&includeDisabledAccounts=false&ggEnabled=true";
    let mut names: HashMap<String, String> = HashMap::new();
    let mut emails: HashMap<String, String> = HashMap::new();
    for chunk in lookup_keys.chunks(100) {
        let Ok(answer) = transport
            .send(Request::with_body(Method::Post, url, json!(chunk)))
            .await
        else {
            continue;
        };
        if !answer.is_success() {
            continue;
        }
        let Some(items) = answer.body.get("value").and_then(Value::as_array) else {
            continue;
        };
        for item in items {
            let Some(raw_mri) = item.get("mri").and_then(Value::as_str) else {
                continue;
            };
            let key = personal_short_profile_key(raw_mri);
            if key.is_empty() {
                continue;
            }
            if let Some(name) = item
                .get("displayName")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|name| !name.is_empty())
            {
                names.insert(key.clone(), name.to_owned());
            }
            if let Some(email) = item
                .get("email")
                .or_else(|| item.get("mail"))
                .or_else(|| item.get("userPrincipalName"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|email| email.contains('@'))
            {
                emails.insert(key, email.to_owned());
            }
        }
    }
    for summary in summaries.iter_mut() {
        if summary.kind != ConversationKind::Direct {
            continue;
        }
        let Some(pid) = summary.direct_participant_id.as_deref() else {
            continue;
        };
        let key = personal_short_profile_key(pid);
        if summary.title.trim().is_empty()
            && let Some(name) = names.get(&key)
        {
            summary.title = name.clone();
        }
        if summary.direct_participant_email.is_none()
            && let Some(email) = emails.get(&key)
        {
            summary.direct_participant_email = Some(email.clone());
        }
    }
}

fn personal_short_profile_key(id_or_mri: &str) -> String {
    let trimmed = id_or_mri.trim();
    if trimmed.is_empty() {
        String::new()
    } else if trimmed.starts_with("8:") {
        trimmed.to_owned()
    } else if trimmed.starts_with("live:") || trimmed.starts_with("orgid:") {
        format!("8:{trimmed}")
    } else {
        format!("8:orgid:{trimmed}")
    }
}

fn summaries_from_csa_chats(
    rows: &[Value],
    account_id: &AccountId,
    signed_in_mri: &str,
) -> Vec<ConversationSummary> {
    rows.iter()
        .filter_map(|row| summary_from_csa_chat(row, account_id, signed_in_mri))
        .collect()
}

fn summary_from_csa_chat(
    row: &Value,
    account_id: &AccountId,
    signed_in_mri: &str,
) -> Option<ConversationSummary> {
    let id = row["id"].as_str()?.to_string();
    let kind = conversation_kind(row)?;
    if !kind.is_stored() {
        return None;
    }
    let title = row["title"]
        .as_str()
        .map(str::trim)
        .filter(|topic| !topic.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            row.pointer("/chatTitle/shortTitle")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
        })
        .or_else(|| {
            let names = other_member_names(row, signed_in_mri);
            if names.is_empty() {
                None
            } else if kind == ConversationKind::Direct {
                names.into_iter().next()
            } else {
                Some(names.join(", "))
            }
        })
        .or_else(|| {
            if row["isLastMessageFromMe"].as_bool() == Some(true) {
                return None;
            }
            row.pointer("/lastMessage/imdisplayname")
                .or_else(|| row.pointer("/lastMessage/imDisplayName"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
        })
        .unwrap_or_default();
    let latest_line = chatsvc::strip_html(
        row.pointer("/lastMessage/content")
            .and_then(Value::as_str)
            .unwrap_or(""),
    );
    let unread_count = row["unreadCount"]
        .as_u64()
        .or_else(|| row["unread"].as_bool().map(u64::from))
        .or_else(|| row["isRead"].as_bool().map(|read| u64::from(!read)))
        .unwrap_or(0) as u32;
    Some(ConversationSummary {
        id,
        account_id: account_id.clone(),
        context: ContextKind::Personal,
        kind,
        title,
        unread_count,
        latest_line,
        latest_from_self: row["isLastMessageFromMe"].as_bool() == Some(true),
        presence: None,
        direct_participant_email: direct_participant_email(row, signed_in_mri),
        direct_participant_id: direct_participant_object_id(row, signed_in_mri),
    })
}

fn other_member_names(row: &Value, signed_in_mri: &str) -> Vec<String> {
    row["members"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|member| {
            member
                .get("mri")
                .and_then(Value::as_str)
                .is_none_or(|mri| !same_account_mri(mri, signed_in_mri))
        })
        .filter_map(|member| {
            member["friendlyName"]
                .as_str()
                .or_else(|| member["displayName"].as_str())
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
        })
        .collect()
}

/// Email of the other Direct **Participant** from CSA `members[].email`.
/// The signed-in **Account** is `signed_in_mri` (the same identity directory search uses),
/// and also the member who sent the latest message when `isLastMessageFromMe` is set.
/// Missing email stays empty — no MRI stand-in.
fn direct_participant_email(row: &Value, signed_in_mri: &str) -> Option<String> {
    if conversation_kind(row) != Some(ConversationKind::Direct) {
        return None;
    }
    let members = row.get("members")?.as_array()?;
    let self_mri = signed_in_member_mri(row);
    members.iter().find_map(|member| {
        let mri = member.get("mri").and_then(Value::as_str);
        if self_mri.is_some() && mri == self_mri {
            return None;
        }
        if mri.is_some_and(|mri| same_account_mri(mri, signed_in_mri)) {
            return None;
        }
        member_email(member)
    })
}

fn direct_participant_object_id(row: &Value, signed_in_mri: &str) -> Option<String> {
    if conversation_kind(row) != Some(ConversationKind::Direct) {
        return None;
    }
    let members = row.get("members")?.as_array()?;
    let self_mri = signed_in_member_mri(row);
    members.iter().find_map(|member| {
        let mri = member.get("mri").and_then(Value::as_str)?;
        if self_mri.is_some() && Some(mri) == self_mri {
            return None;
        }
        if same_account_mri(mri, signed_in_mri) {
            return None;
        }
        let id = if mri.starts_with("8:live:") {
            mri.to_owned()
        } else {
            mri_object_id(mri).to_owned()
        };
        (!id.is_empty()).then_some(id)
    })
}

fn member_email(member: &Value) -> Option<String> {
    ["email", "mail", "userPrincipalName"]
        .into_iter()
        .find_map(|key| {
            member
                .get(key)
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|email| !email.is_empty())
                .map(str::to_owned)
        })
}

fn same_account_mri(member_mri: &str, signed_in_mri: &str) -> bool {
    member_mri == signed_in_mri || mri_object_id(member_mri) == mri_object_id(signed_in_mri)
}

fn mri_object_id(mri: &str) -> &str {
    mri.strip_prefix("8:orgid:")
        .or_else(|| mri.strip_prefix("8:live:"))
        .unwrap_or(mri)
}

fn signed_in_member_mri(row: &Value) -> Option<&str> {
    let from = row.pointer("/lastMessage/from").and_then(Value::as_str);
    match row.get("isLastMessageFromMe").and_then(Value::as_bool) {
        Some(true) => from,
        Some(false) => {
            let from = from?;
            let members = row.get("members")?.as_array()?;
            let mut others = members.iter().filter_map(|member| {
                member
                    .get("mri")
                    .and_then(Value::as_str)
                    .filter(|mri| *mri != from)
            });
            let self_mri = others.next()?;
            others.next().is_none().then_some(self_mri)
        }
        None => None,
    }
}

/// Fetch the latest Personal messages for one Conversation via page-fetch.
pub async fn latest_personal_messages<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
) -> Result<Vec<ChatLine>, ProviderError> {
    PersonalProtocol::new()
        .ensure_researched(PersonalOperation::ReadMessages)
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let natives = fetch_messages(&transport, conversation_id)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(natives
        .iter()
        .filter_map(|message| chat_line_from_message(message, ""))
        .collect())
}

/// Send plain text on a Personal Conversation via page-fetch (no consumer token in Rust).
pub async fn send_personal_text<T: MessageTransport>(
    transport: T,
    conversation_id: &str,
    text: &str,
    display_name: &str,
) -> Result<String, ProviderError> {
    PersonalProtocol::new()
        .ensure_researched(PersonalOperation::SendMessage)
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let messages = Messages::for_personal(transport);
    let html = if text.contains("```") {
        crate::org_chat::format_outgoing_chat_html(text)
    } else {
        format!("<p>{}</p>", html_escape(text))
    };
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

fn html_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Map a chatsvc Personal `NotResearched` error into a visible Hub `ProviderError`.
pub fn personal_not_researched(operation: PersonalOperation) -> ProviderError {
    match PersonalProtocol::new().ensure_researched(operation) {
        Ok(()) => ProviderError::new(format!(
            "personal Teams operation `{}` unexpectedly open",
            operation.as_str()
        )),
        Err(err) => ProviderError::with_kind(ProviderErrorKind::NotResearched, err.to_string()),
    }
}

/// Visible gate for Personal realtime until `teams.live.com` Trouter is captured in Wave 2.
pub fn start_personal_realtime() -> Result<(), ProviderError> {
    Err(personal_not_researched(PersonalOperation::RealtimeConnect))
}

/// Visible gate for Personal surfaces that are not a chatsvc `PersonalOperation` yet
/// (Channel list, cards, GIFs, ScheduledMessage).
pub fn personal_surface_not_researched(surface: &str) -> ProviderError {
    ProviderError::with_kind(
        ProviderErrorKind::NotResearched,
        format!(
            "personal Teams operation `{surface}` is not researched yet; capture teams.live.com first"
        ),
    )
}

/// Personal ChatProvider holding CSA-mapped summaries (Hub cache / tests).
#[derive(Debug, Clone)]
pub struct TeamsPersonalLibraryChat {
    account_id: AccountId,
    health: SessionHealth,
    conversations: Vec<ConversationSummary>,
    messages: Vec<(String, Vec<ChatLine>)>,
    directory_hits: Vec<DirectoryPerson>,
    directory_search_error: Option<String>,
    my_user_id: String,
    display_name: String,
    sent_texts: Vec<(String, String)>,
    live_page_fetch: Option<PersonalLivePageFetchHandle>,
    last_message_epochs: Arc<Mutex<HashMap<String, i64>>>,
    background_inbox: Arc<PersonalBackgroundInbox>,
    background_directory: Arc<PersonalBackgroundDirectory>,
    background_presence: Arc<PersonalBackgroundPresence>,
    background_media: Arc<PersonalBackgroundMedia>,
}

#[derive(Debug)]
struct PersonalBackgroundInbox {
    running: AtomicBool,
    result: Mutex<Option<Result<Vec<ConversationSummary>, String>>>,
}

#[derive(Debug)]
struct FinishedPersonalDirectorySearch {
    query: String,
    people: Result<Vec<DirectoryPerson>, String>,
}

#[derive(Debug)]
struct PersonalBackgroundDirectory {
    running: AtomicBool,
    generation: AtomicU64,
    result: Mutex<Option<FinishedPersonalDirectorySearch>>,
}

impl Default for PersonalBackgroundDirectory {
    fn default() -> Self {
        Self {
            running: AtomicBool::new(false),
            generation: AtomicU64::new(0),
            result: Mutex::new(None),
        }
    }
}

#[derive(Debug, Default)]
struct PersonalBackgroundPresence {
    result: Mutex<Vec<(String, PresenceStatus)>>,
    inflight: Mutex<HashSet<String>>,
}

type FetchedMediaEntry = (String, Result<Vec<u8>, String>);

#[derive(Debug, Default)]
struct PersonalBackgroundMedia {
    result: Mutex<Vec<FetchedMediaEntry>>,
    started: Mutex<HashSet<String>>,
}

impl Default for PersonalBackgroundInbox {
    fn default() -> Self {
        Self {
            running: AtomicBool::new(false),
            result: Mutex::new(None),
        }
    }
}

impl TeamsPersonalLibraryChat {
    /// Live attach placeholder: Offline until library listings are applied (no empty Connected stub).
    pub fn awaiting_listings(account_id: AccountId) -> Self {
        Self {
            health: SessionHealth::Offline,
            ..Self::connected(account_id, Vec::new())
        }
    }

    pub fn connected(account_id: AccountId, conversations: Vec<ConversationSummary>) -> Self {
        Self {
            account_id,
            health: SessionHealth::Connected,
            conversations,
            messages: Vec::new(),
            directory_hits: Vec::new(),
            directory_search_error: None,
            my_user_id: "me".into(),
            display_name: String::new(),
            sent_texts: Vec::new(),
            live_page_fetch: None,
            last_message_epochs: Arc::default(),
            background_inbox: Arc::new(PersonalBackgroundInbox::default()),
            background_directory: Arc::new(PersonalBackgroundDirectory::default()),
            background_presence: Arc::new(PersonalBackgroundPresence::default()),
            background_media: Arc::new(PersonalBackgroundMedia::default()),
        }
    }

    /// Plain-text sends recorded by the Hub-facing ChatProvider (page-fetch is async).
    pub fn sent_texts(&self) -> &[(String, String)] {
        &self.sent_texts
    }

    pub async fn fetch_with_transport<T: MessageTransport>(
        transport: T,
        account_id: AccountId,
        signed_in_mri: &str,
    ) -> Result<Self, ProviderError> {
        let conversations =
            list_personal_conversations(transport, &account_id, signed_in_mri).await?;
        Ok(Self::connected(account_id, conversations).with_my_user_id(signed_in_mri))
    }

    /// Place a finished background listing for the next Hub apply. Shares the inbox slot across clones.
    pub fn stage_background_listing(&self, conversations: Vec<ConversationSummary>) {
        *self.background_inbox.result.lock().expect("Personal-Inbox") = Some(Ok(conversations));
    }

    pub fn with_messages(mut self, conversation_id: &str, lines: Vec<ChatLine>) -> Self {
        self.messages.push((conversation_id.to_owned(), lines));
        self
    }

    /// Live Personal ChatProvider bound to a live `teams.live.com` `session::Session`.
    pub fn live_session(
        account_id: AccountId,
        runtime: tokio::runtime::Handle,
        session: session::Session,
    ) -> Self {
        Self::connected(account_id, Vec::new()).with_live_page_fetch(
            runtime,
            Arc::new(PersonalSessionPageFetchTransport::new(session)),
        )
    }

    /// Display name used when posting plain text on Personal `teams.live.com`.
    pub fn with_display_name(mut self, display_name: impl Into<String>) -> Self {
        self.display_name = display_name.into();
        self
    }

    /// Attach a live `teams.live.com` page-fetch transport for researched Personal operations.
    pub fn with_live_page_fetch(
        mut self,
        runtime: tokio::runtime::Handle,
        transport: Arc<dyn PersonalLivePageFetchTransport>,
    ) -> Self {
        self.live_page_fetch = Some(PersonalLivePageFetchHandle { runtime, transport });
        self
    }

    /// Seed **DirectoryPerson** hits for Hub search tests (no transport).
    pub fn with_directory_hits(mut self, hits: Vec<DirectoryPerson>) -> Self {
        self.directory_hits = hits;
        self
    }

    /// Force directory search to fail while leaving Conversation lists alone.
    pub fn with_directory_search_error(mut self, message: impl Into<String>) -> Self {
        self.directory_search_error = Some(message.into());
        self
    }

    /// Local user id used when opening a **DirectoryPerson**.
    pub fn with_my_user_id(mut self, my_user_id: impl Into<String>) -> Self {
        self.my_user_id = my_user_id.into();
        self
    }
}

impl ChatProvider for TeamsPersonalLibraryChat {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        self.health
    }

    fn begin_media_fetch(&self, url: &str) -> bool {
        if !url.starts_with("https://") {
            return false;
        }
        let Some(live) = &self.live_page_fetch else {
            return false;
        };
        {
            let mut started = self
                .background_media
                .started
                .lock()
                .expect("Personal-Media");
            if !started.insert(url.to_owned()) {
                return false;
            }
        }
        let transport = Arc::clone(&live.transport);
        let runtime = live.runtime.clone();
        let url = url.to_owned();
        let background = Arc::clone(&self.background_media);
        std::thread::spawn(move || {
            let fetched = transport
                .fetch_media_bytes(&runtime, &url)
                .map_err(|err| err.message);
            background
                .result
                .lock()
                .expect("Personal-Media")
                .push((url, fetched));
        });
        true
    }

    fn take_fetched_media(&self) -> Vec<(String, Result<Vec<u8>, String>)> {
        std::mem::take(&mut *self.background_media.result.lock().expect("Personal-Media"))
    }

    fn begin_direct_presence(&self, participant_id: &str) -> bool {
        let Some(live) = &self.live_page_fetch else {
            return false;
        };
        {
            let mut inflight = self
                .background_presence
                .inflight
                .lock()
                .expect("Personal-Presence");
            if !inflight.insert(participant_id.to_owned()) {
                return true;
            }
        }
        let transport = Arc::clone(&live.transport);
        let runtime = live.runtime.clone();
        let participant_id = participant_id.to_owned();
        let background = Arc::clone(&self.background_presence);
        std::thread::spawn(move || {
            let found = transport.lookup_participant_presence(&runtime, &participant_id);
            let mut inflight = background.inflight.lock().expect("Personal-Presence");
            match found {
                Ok(presence) => {
                    inflight.remove(&participant_id);
                    background
                        .result
                        .lock()
                        .expect("Personal-Presence")
                        .push((participant_id, presence));
                }
                Err(_) => {
                    inflight.remove(&participant_id);
                }
            }
        });
        true
    }

    fn take_direct_presence(&self) -> Option<(String, PresenceStatus)> {
        self.background_presence
            .result
            .lock()
            .expect("Personal-Presence")
            .pop()
    }

    fn begin_background_inbox_refresh(&self) -> bool {
        let Some(live) = &self.live_page_fetch else {
            return false;
        };
        if self.background_inbox.running.swap(true, Ordering::AcqRel) {
            return true;
        }
        let runtime = live.runtime.clone();
        let transport = Arc::clone(&live.transport);
        let account_id = self.account_id.clone();
        let signed_in_mri = self.my_user_id.clone();
        let epochs = Arc::clone(&self.last_message_epochs);
        let background = Arc::clone(&self.background_inbox);
        std::thread::spawn(move || {
            let listed = transport.list_conversations(&runtime, &account_id, &signed_in_mri);
            let stored = match listed {
                Ok(listing) => {
                    *epochs.lock().expect("Personal-Aktivität") = listing.last_message_epochs;
                    Ok(listing.conversations)
                }
                Err(err) => Err(err.message),
            };
            *background.result.lock().expect("Personal-Inbox") = Some(stored);
            background.running.store(false, Ordering::Release);
        });
        true
    }

    fn background_inbox_refresh_pending(&self) -> bool {
        self.background_inbox.running.load(Ordering::Acquire)
            || self
                .background_inbox
                .result
                .lock()
                .expect("Personal-Inbox")
                .is_some()
    }

    fn take_background_inbox_refresh(
        &self,
    ) -> Option<Result<Vec<ConversationSummary>, ProviderError>> {
        self.background_inbox
            .result
            .lock()
            .expect("Personal-Inbox")
            .take()
            .map(|result| result.map_err(ProviderError::new))
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        if let Some(live) = &self.live_page_fetch {
            let listing = live.transport.list_conversations(
                &live.runtime,
                &self.account_id,
                &self.my_user_id,
            )?;
            *self.last_message_epochs.lock().expect("Personal-Aktivität") =
                listing.last_message_epochs;
            return Ok(listing.conversations);
        }
        Ok(self.conversations.clone())
    }

    fn latest_message_epoch_secs(&self, conversation_id: &str) -> Option<i64> {
        self.last_message_epochs
            .lock()
            .expect("Personal-Aktivität")
            .get(conversation_id)
            .copied()
    }

    fn latest_messages(&self, conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        if let Some(live) = &self.live_page_fetch {
            return live
                .transport
                .latest_messages(&live.runtime, conversation_id);
        }
        self.messages
            .iter()
            .find(|(id, _)| id == conversation_id)
            .map(|(_, lines)| lines.clone())
            .ok_or_else(|| ProviderError::new(format!("keine Nachrichten für {conversation_id}")))
    }

    fn send_text(&mut self, conversation_id: &str, text: &str) -> Result<(), ProviderError> {
        let sent_id = if let Some(live) = &self.live_page_fetch {
            Some(live.transport.send_text(
                &live.runtime,
                conversation_id,
                text,
                &self.display_name,
            )?)
        } else {
            None
        };
        self.sent_texts
            .push((conversation_id.to_string(), text.to_string()));
        if let Some((_, lines)) = self
            .messages
            .iter_mut()
            .find(|(id, _)| id == conversation_id)
        {
            lines.push(ChatLine::plain(
                sent_id.unwrap_or_else(|| format!("local-{}", lines.len())),
                text.to_string(),
            ));
        }
        Ok(())
    }

    fn mark_read(&mut self, _conversation_id: &str) -> Result<(), ProviderError> {
        Err(personal_not_researched(PersonalOperation::ReadReceipts))
    }

    fn list_channels(&self) -> Result<Vec<ChannelSummary>, ProviderError> {
        Err(personal_surface_not_researched("channel"))
    }

    fn add_reaction(
        &mut self,
        _conversation_id: &str,
        _message_id: &str,
        _reaction: &str,
    ) -> Result<(), ProviderError> {
        Err(personal_not_researched(PersonalOperation::React))
    }

    fn remove_reaction(
        &mut self,
        _conversation_id: &str,
        _message_id: &str,
        _reaction: &str,
    ) -> Result<(), ProviderError> {
        Err(personal_not_researched(PersonalOperation::React))
    }

    fn invoke_card_action(
        &mut self,
        _conversation_id: &str,
        _message_id: &str,
        _action_name: &str,
        _action_value_json: &str,
    ) -> Result<(), ProviderError> {
        Err(personal_surface_not_researched("card"))
    }

    fn send_gif(
        &mut self,
        _conversation_id: &str,
        _gif_url: &str,
        _title: &str,
    ) -> Result<(), ProviderError> {
        Err(personal_surface_not_researched("gif"))
    }

    fn search_directory_people(&self, query: &str) -> Result<Vec<DirectoryPerson>, ProviderError> {
        if let Some(message) = &self.directory_search_error {
            return Err(ProviderError::new(message.clone()));
        }
        if let Some(live) = &self.live_page_fetch {
            return live
                .transport
                .search_directory_people(&live.runtime, &self.account_id, query);
        }
        Ok(self.directory_hits.clone())
    }

    fn begin_directory_search(&self, query: &str) -> bool {
        let Some(live) = &self.live_page_fetch else {
            return false;
        };
        let generation = self
            .background_directory
            .generation
            .fetch_add(1, Ordering::AcqRel)
            + 1;
        self.background_directory
            .running
            .store(true, Ordering::Release);
        let transport = Arc::clone(&live.transport);
        let runtime = live.runtime.clone();
        let account_id = self.account_id.clone();
        let query = query.to_owned();
        let background = Arc::clone(&self.background_directory);
        std::thread::spawn(move || {
            let found = transport.search_directory_people(&runtime, &account_id, &query);
            let mut slot = background.result.lock().expect("Personal-Directory");
            if background.generation.load(Ordering::Acquire) == generation {
                *slot = Some(FinishedPersonalDirectorySearch {
                    query,
                    people: found.map_err(|err| err.message),
                });
                background.running.store(false, Ordering::Release);
            }
        });
        true
    }

    fn directory_search_pending(&self) -> bool {
        self.background_directory.running.load(Ordering::Acquire)
            || self
                .background_directory
                .result
                .lock()
                .expect("Personal-Directory")
                .is_some()
    }

    fn take_directory_search(
        &self,
    ) -> Option<(String, Result<Vec<DirectoryPerson>, ProviderError>)> {
        self.background_directory
            .result
            .lock()
            .expect("Personal-Directory")
            .take()
            .map(|finished| (finished.query, finished.people.map_err(ProviderError::new)))
    }

    fn open_directory_person(
        &mut self,
        person: &DirectoryPerson,
    ) -> Result<(ConversationSummary, Participant), ProviderError> {
        let (conversation, participant) = open_personal_directory_person(person, &self.my_user_id)?;
        if !self
            .conversations
            .iter()
            .any(|row| row.id == conversation.id)
        {
            self.conversations.push(conversation.clone());
        }
        Ok((conversation, participant))
    }

    fn edit_message(
        &mut self,
        _conversation_id: &str,
        _message_id: &str,
        _text: &str,
    ) -> Result<(), ProviderError> {
        Err(personal_not_researched(PersonalOperation::EditMessage))
    }

    fn soft_delete_message(
        &mut self,
        _conversation_id: &str,
        _message_id: &str,
    ) -> Result<(), ProviderError> {
        Err(personal_not_researched(PersonalOperation::DeleteMessage))
    }

    fn undo_delete_message(
        &mut self,
        _conversation_id: &str,
        _message_id: &str,
    ) -> Result<(), ProviderError> {
        Err(personal_not_researched(PersonalOperation::DeleteMessage))
    }

    fn set_typing(&mut self, _conversation_id: &str, _active: bool) -> Result<(), ProviderError> {
        Err(personal_not_researched(PersonalOperation::Typing))
    }

    fn typing_hints(&self, _conversation_id: &str) -> Result<Vec<TypingHint>, ProviderError> {
        Err(personal_not_researched(PersonalOperation::Typing))
    }

    fn read_receipts(&self, _conversation_id: &str) -> Result<Vec<ReadReceipt>, ProviderError> {
        Err(personal_not_researched(PersonalOperation::ReadReceipts))
    }

    fn create_scheduled_message(
        &mut self,
        _conversation_or_channel_id: &str,
        _text: &str,
        _send_at_epoch_secs: i64,
    ) -> Result<ScheduledMessage, ProviderError> {
        Err(personal_surface_not_researched("scheduled_message"))
    }

    fn cancel_scheduled_message(
        &mut self,
        _scheduled_message_id: &str,
    ) -> Result<(), ProviderError> {
        Err(personal_surface_not_researched("scheduled_message"))
    }
}

/// Personal Presence always fails until a capture marks the route researched.
#[derive(Debug, Clone)]
pub struct TeamsPersonalLibraryPresence {
    account_id: AccountId,
    account_presence: Option<PresenceStatus>,
}

impl TeamsPersonalLibraryPresence {
    pub fn new(account_id: AccountId) -> Self {
        Self {
            account_id,
            account_presence: None,
        }
    }

    /// Personal Account Presence already mapped from chatsvc.
    pub fn connected(account_id: AccountId, status: PresenceStatus) -> Self {
        Self {
            account_id,
            account_presence: Some(status),
        }
    }
}

impl PresenceProvider for TeamsPersonalLibraryPresence {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn current_presence(&self) -> Result<PresenceStatus, ProviderError> {
        self.account_presence
            .ok_or_else(|| personal_not_researched(PersonalOperation::Presence))
    }

    fn presence_for_participant(
        &self,
        _participant_id: &str,
    ) -> Result<PresenceStatus, ProviderError> {
        Err(personal_not_researched(PersonalOperation::Presence))
    }
}

pub use crate::personal_call::TeamsPersonalLibraryCall;

fn conversation_kind(row: &Value) -> Option<ConversationKind> {
    let id = row["id"].as_str().unwrap_or("");
    if matches!(row["threadType"].as_str(), Some("topic" | "space")) {
        return Some(ConversationKind::Channel);
    }
    if row["isOneOnOne"].as_bool() == Some(true)
        || id.ends_with("@unq.gbl.spaces")
        || id == "48:notes"
    {
        return Some(ConversationKind::Direct);
    }
    match row["chatType"].as_str() {
        Some("meeting") => Some(ConversationKind::MeetingChat),
        Some("oneOnOne") => Some(ConversationKind::Direct),
        _ => Some(ConversationKind::Group),
    }
}
