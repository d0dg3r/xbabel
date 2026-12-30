use percent_encoding::percent_decode_str;
use serde_json::Value;
use session::{Request, Scope, Session};

use crate::error::{Error, Result};
use crate::messages::{MessageTransport, SessionMessageTransport, encode, ensure_success};
use crate::pins::{CSA_RESOURCE, CSA_SCOPE, CsaTransport, DEFAULT_REGION, SessionTransport};

const VIEW: &str = "view=msnp24Equivalent";
const NEWEST_ANCHOR_SLACK_MS: i64 = 60_000;

/// One page of the conversation list as the chat service sends it; `next_url` lists older conversations.
#[derive(Debug, Clone, PartialEq)]
pub struct ConversationPage {
    pub conversations: Vec<Value>,
    pub next_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MessagePage {
    pub messages: Vec<Value>,
    pub has_older: bool,
    pub oldest_arrival_ms: Option<i64>,
}

/// One chat with its members and meeting details, from the chat service aggregator.
pub async fn aggregator_chat(session: &Session, chat_id: &str) -> Result<Value> {
    let url = format!(
        "https://teams.cloud.microsoft/api/csa/{DEFAULT_REGION}/api/v1/teams/users/me/chats/{}",
        encode(chat_id)
    );
    let transport = SessionTransport::with_scope(session, Scope::new(CSA_RESOURCE, CSA_SCOPE));
    let answer = transport.send(Request::get(url)).await?;
    ensure_success(&answer)?;
    Ok(answer.body)
}

/// Raw reads of chats, threads and messages for the native chat path.
pub struct ChatListing<T: MessageTransport = SessionMessageTransport> {
    transport: T,
    region: String,
}

impl ChatListing<SessionMessageTransport> {
    pub fn new(session: &Session) -> Self {
        ChatListing::with_transport(SessionMessageTransport::new(session), DEFAULT_REGION)
    }
}

impl<T: MessageTransport> ChatListing<T> {
    pub fn with_transport(transport: T, region: &str) -> Self {
        ChatListing {
            transport,
            region: region.to_owned(),
        }
    }

    fn conversations_url(&self) -> String {
        format!(
            "https://teams.cloud.microsoft/api/chatsvc/{}/v1/users/ME/conversations",
            self.region
        )
    }

    pub fn first_page_url(&self, page_size: usize) -> String {
        format!("{}?{VIEW}&pageSize={page_size}", self.conversations_url())
    }

    pub async fn page(&self, url: &str) -> Result<ConversationPage> {
        let body = self.get(url).await?;
        let conversations = body
            .get("conversations")
            .and_then(Value::as_array)
            .cloned()
            .ok_or_else(|| Error::UnexpectedAnswer("no conversations list".into()))?;
        let next_url = body
            .pointer("/_metadata/backwardLink")
            .and_then(Value::as_str)
            .filter(|link| !link.is_empty() && *link != url && !conversations.is_empty())
            .map(str::to_owned);
        Ok(ConversationPage {
            conversations,
            next_url,
        })
    }

    pub async fn conversation(&self, conversation_id: &str) -> Result<Value> {
        let url = crate::conversations::thread_url(&self.region, conversation_id);
        self.get(&url).await
    }

    /// The thread with its members; members carry ids and roles but no names.
    pub async fn thread(&self, thread_id: &str) -> Result<Value> {
        let url = format!(
            "https://teams.cloud.microsoft/api/chatsvc/{}/v1/threads/{}?{VIEW}",
            self.region,
            encode(thread_id)
        );
        self.get(&url).await
    }

    /// A channel's thread summary may only contain the current user. Teams reads
    /// the complete roster from the paged members collection instead.
    pub async fn channel_members(&self, channel_id: &str) -> Result<Vec<Value>> {
        let base = format!(
            "https://teams.cloud.microsoft/api/chatsvc/{}/v1/threads/{}/members",
            self.region,
            encode(channel_id)
        );
        let mut url = format!("{base}?{VIEW}&selectMemberRoles=User%7CAdmin%7CGuest&pageSize=100");
        let mut members = Vec::new();
        let mut visited = std::collections::HashSet::new();
        while visited.insert(url.clone()) {
            let mut page = self.get(&url).await?;
            let rows = page["members"]
                .as_array_mut()
                .ok_or_else(|| Error::UnexpectedAnswer("missing channel members".into()))?;
            members.append(rows);
            let Some(link) = page["nextLink"].as_str().filter(|s| !s.is_empty()) else {
                return Ok(members);
            };
            let query = member_page_query(channel_id, link)
                .ok()
                .flatten()
                .filter(|q| !q.is_empty())
                .ok_or_else(|| Error::UnexpectedAnswer("invalid channel roster link".into()))?;
            url = format!("{base}?{query}");
        }
        Err(Error::UnexpectedAnswer(
            "repeated channel roster link".into(),
        ))
    }

    /// Newest arrival first; with `before_ms` only messages that arrived before it.
    /// The plain message list is ordered by last change, so an edit would move an old message into the newest page.
    pub async fn messages(
        &self,
        conversation_id: &str,
        before_ms: Option<i64>,
        page_size: usize,
    ) -> Result<MessagePage> {
        let base = format!(
            "{}/{}/messages",
            self.conversations_url(),
            encode(conversation_id)
        );
        let anchor_ms = before_ms.map_or_else(
            || chrono::Utc::now().timestamp_millis() + NEWEST_ANCHOR_SLACK_MS,
            |before_ms| before_ms - 1,
        );
        let url = format!(
            "{base}/epochTimeStamp/{anchor_ms}?pageSize={page_size}&direction=BACKWARD&includeMetadata=true&locationType=Primary"
        );
        let body = self.get(&url).await?;
        let messages: Vec<Value> = body
            .get("messages")
            .and_then(Value::as_array)
            .cloned()
            .ok_or_else(|| Error::UnexpectedAnswer("no messages list".into()))?
            .into_iter()
            .filter(|message| before_ms.is_none_or(|before| arrival_ms(message) < Some(before)))
            .collect();
        let has_older = body
            .pointer("/_metadata/backwardLink")
            .and_then(Value::as_str)
            .is_some_and(|link| !link.is_empty())
            && !messages.is_empty();
        let oldest_arrival_ms = messages.iter().filter_map(arrival_ms).min();
        Ok(MessagePage {
            messages,
            has_older,
            oldest_arrival_ms,
        })
    }

    pub async fn message(&self, conversation_id: &str, message_id: &str) -> Result<Value> {
        let url = format!(
            "{}/{}/messages/{}?{VIEW}",
            self.conversations_url(),
            encode(conversation_id),
            encode(message_id)
        );
        self.get(&url).await
    }

    async fn get(&self, url: &str) -> Result<Value> {
        let answer = self.transport.send(Request::get(url)).await?;
        ensure_success(&answer)?;
        Ok(answer.body)
    }
}

const REGIONAL_HOST_SUFFIXES: [&str; 2] = [".msg.teams.microsoft.com", ".msg.teams.microsoft.us"];
const PROXY_HOSTS: [&str; 6] = [
    "teams.cloud.microsoft",
    "teams.cloud.microsoft.mcas.ms",
    "teams.microsoft.com",
    "teams.microsoft.com.mcas.ms",
    "gov.teams.microsoft.us",
    "dod.teams.microsoft.us",
];

/// The query of a member page `link` of `channel_id`, or, when the link is
/// not followed, a description of its host and path shape without ids, tokens or query.
fn member_page_query(channel_id: &str, link: &str) -> std::result::Result<Option<String>, String> {
    // The parser would read `\` as `/`, drop tabs and newlines, and resolve dot segments: judge
    // the link as sent.
    let raw_path = raw_path(link);
    if link.contains(|c: char| c == '\\' || c.is_ascii_control() || c.is_whitespace())
        || raw_path.split('/').any(unsafe_segment)
    {
        return Err("escaping path".to_owned());
    }
    let parsed = url::Url::parse(link).map_err(|_| "unparsable".to_owned())?;
    // The parser lowercases the host and drops an explicit default port.
    let host = parsed.host_str().unwrap_or_default();
    let shape = || {
        let segments: Vec<&str> = parsed
            .path_segments()
            .into_iter()
            .flatten()
            .map(|segment| match segment {
                "api" | "chatsvc" | "v1" | "threads" | "members" => segment,
                _ => "*",
            })
            .collect();
        format!("host {host}, path /{}", segments.join("/"))
    };
    if parsed.scheme() != "https"
        || parsed.port().is_some()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
    {
        return Err(shape());
    }
    let segments: Vec<&str> = parsed.path_segments().into_iter().flatten().collect();
    let tail = if PROXY_HOSTS.contains(&host) {
        match segments.as_slice() {
            ["api", "chatsvc", region, "v1", rest @ ..] if !region.is_empty() => rest,
            _ => return Err(shape()),
        }
    } else if REGIONAL_HOST_SUFFIXES
        .iter()
        .any(|suffix| host.ends_with(suffix) && host.len() > suffix.len())
    {
        match segments.as_slice() {
            ["v1", rest @ ..] => rest,
            _ => return Err(shape()),
        }
    } else {
        return Err(shape());
    };
    let ["threads", thread, "members"] = tail else {
        return Err(shape());
    };
    let named = percent_decode_str(thread).decode_utf8().ok();
    if named.as_deref() != Some(channel_id) {
        return Err(shape());
    }
    Ok(parsed.query().map(str::to_owned))
}

/// The path of `link` as written, between the authority and the query or fragment.
fn raw_path(link: &str) -> &str {
    let after_scheme = link.split_once("://").map_or(link, |(_, rest)| rest);
    let path_and_rest = after_scheme
        .find(['/', '?', '#'])
        .map_or("", |at| &after_scheme[at..]);
    path_and_rest.split(['?', '#']).next().unwrap_or_default()
}

/// `.`, `..` or a backslash, also percent-encoded (once or twice).
fn unsafe_segment(segment: &str) -> bool {
    let once = percent_decode_str(segment).decode_utf8_lossy();
    let twice = percent_decode_str(&once).decode_utf8_lossy().into_owned();
    [segment, once.as_ref(), twice.as_str()]
        .into_iter()
        .any(|form| form == "." || form == ".." || form.contains('\\'))
}

fn arrival_ms(message: &Value) -> Option<i64> {
    crate::json_id::id_text(message.get("id")?)?.parse().ok()
}

/// When the message last changed: its `version`, else its arrival.
pub(crate) fn change_ms(message: &Value) -> Option<i64> {
    message
        .get("version")
        .and_then(crate::json_id::id_text)
        .and_then(|version| version.parse().ok())
        .or_else(|| arrival_ms(message))
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::sync::Mutex;

    use serde_json::json;
    use session::ApiResponse;

    use super::*;

    struct Canned {
        answers: Mutex<VecDeque<Value>>,
        requests: Mutex<Vec<String>>,
    }

    impl MessageTransport for &Canned {
        async fn send(&self, request: Request) -> Result<ApiResponse> {
            self.requests.lock().unwrap().push(request.url.clone());
            Ok(ApiResponse {
                status: 200,
                body: self.answers.lock().unwrap().pop_front().unwrap_or_default(),
                retry_after: None,
            })
        }
    }

    fn canned(answers: Vec<Value>) -> Canned {
        Canned {
            answers: Mutex::new(answers.into()),
            requests: Mutex::new(Vec::new()),
        }
    }

    #[tokio::test]
    async fn channel_roster_follows_member_pages_on_the_original_proxy() {
        let transport = canned(vec![
            json!({"members":[{"id":"8:orgid:self"}],"nextLink":"https://emea.ng.msg.teams.microsoft.com/v1/threads/19%3Ach/members?skip=1"}),
            json!({"members":[{"id":"8:orgid:other"}]}),
        ]);
        let listing = ChatListing::with_transport(&transport, "emea");
        let members = listing.channel_members("19:ch").await.unwrap();
        assert_eq!(
            members,
            [json!({"id":"8:orgid:self"}), json!({"id":"8:orgid:other"})]
        );
        let urls = transport.requests.lock().unwrap();
        assert_eq!(
            urls[1],
            "https://teams.cloud.microsoft/api/chatsvc/emea/v1/threads/19%3Ach/members?skip=1"
        );
    }

    #[tokio::test]
    async fn channel_roster_rejects_links_to_another_thread_instead_of_returning_partial_results() {
        let transport = canned(vec![
            json!({"members":[{"id":"8:orgid:self"}],"nextLink":"https://emea.ng.msg.teams.microsoft.com/v1/threads/other/members?skip=1"}),
        ]);
        let listing = ChatListing::with_transport(&transport, "emea");
        assert!(listing.channel_members("private").await.is_err());
        assert_eq!(transport.requests.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn a_page_links_to_older_conversations() {
        let transport = canned(vec![json!({
            "conversations": [{"id": "19:a@thread.v2"}],
            "_metadata": {"backwardLink": "https://next"},
        })]);
        let listing = ChatListing::with_transport(&transport, "emea");
        let page = listing.page(&listing.first_page_url(50)).await.unwrap();
        assert_eq!(page.conversations.len(), 1);
        assert_eq!(page.next_url.as_deref(), Some("https://next"));
        assert_eq!(
            transport.requests.lock().unwrap()[0],
            "https://teams.cloud.microsoft/api/chatsvc/emea/v1/users/ME/conversations?view=msnp24Equivalent&pageSize=50"
        );
    }

    #[tokio::test]
    async fn older_messages_end_before_the_anchor() {
        let transport = canned(vec![json!({
            "messages": [{"id": "1000"}, {"id": "900"}],
            "_metadata": {"backwardLink": "https://older"},
        })]);
        let listing = ChatListing::with_transport(&transport, "emea");
        let page = listing
            .messages("19:a@thread.v2", Some(1000), 20)
            .await
            .unwrap();
        assert_eq!(page.messages, vec![json!({"id": "900"})]);
        assert!(page.has_older);
        assert!(transport.requests.lock().unwrap()[0].contains("/messages/epochTimeStamp/999?"));
    }
}
