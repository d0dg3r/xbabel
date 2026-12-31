//! Slack chat **Provider** (ADR-0011): fake for Hub tests + live Web API over `reqwest`.

mod edit;
mod inbox_enrichment;
mod latest_page;
mod markup;
mod reactions;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rand::RngCore;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use url::Url;
use xbabel_core::{
    AccountId, ChatLine, ChatProvider, ContextKind, ConversationKind, ConversationSummary,
    MessageActionSupport, ProviderError, SessionHealth,
};

/// The latest line of a Slack file without text. The Hub shows it as a word.
pub const SLACK_FILE_LATEST_LINE: &str = xbabel_core::LatestContent::File.latest_line();

/// User scopes for Hub chat (Spike F / grill) — no public channel flood.
pub const SLACK_USER_SCOPES: &str = concat!(
    "groups:read,groups:history,groups:write,",
    "im:read,im:history,im:write,",
    "mpim:read,mpim:history,mpim:write,",
    "chat:write,users:read,reactions:write"
);

/// OAuth v2 PKCE session for Slack Desktop loopback (ADR-0011).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlackOauthPkce {
    pub client_id: String,
    pub redirect_uri: String,
    pub verifier: String,
    pub code_challenge: String,
    pub state: String,
}

impl SlackOauthPkce {
    pub fn generate(client_id: impl Into<String>, redirect_uri: impl Into<String>) -> Self {
        let mut verifier_bytes = [0u8; 32];
        let mut state_bytes = [0u8; 18];
        let mut rng = rand::rng();
        rng.fill_bytes(&mut verifier_bytes);
        rng.fill_bytes(&mut state_bytes);
        let verifier = URL_SAFE_NO_PAD.encode(verifier_bytes);
        let code_challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
        Self {
            client_id: client_id.into(),
            redirect_uri: redirect_uri.into(),
            verifier,
            code_challenge,
            state: URL_SAFE_NO_PAD.encode(state_bytes),
        }
    }

    pub fn authorize_url(&self) -> String {
        let mut url = Url::parse("https://slack.com/oauth/v2/authorize").expect("auth url");
        {
            let mut q = url.query_pairs_mut();
            q.append_pair("client_id", &self.client_id);
            q.append_pair("user_scope", SLACK_USER_SCOPES);
            q.append_pair("scope", "");
            q.append_pair("redirect_uri", &self.redirect_uri);
            q.append_pair("state", &self.state);
            q.append_pair("code_challenge", &self.code_challenge);
            q.append_pair("code_challenge_method", "S256");
        }
        url.into()
    }
}

/// Result of `oauth.v2.access` (user token).
#[derive(Clone, PartialEq, Eq)]
pub struct SlackOauthTokens {
    pub access_token: String,
    pub team_id: String,
    pub team_name: String,
    pub user_id: String,
}

/// Leaves the secret out (audit B10).
impl std::fmt::Debug for SlackOauthTokens {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SlackOauthTokens")
            .field("team_id", &self.team_id)
            .field("team_name", &self.team_name)
            .field("user_id", &self.user_id)
            .finish_non_exhaustive()
    }
}

/// Exchange authorization `code` for a user token (PKCE + client_secret).
pub fn exchange_slack_oauth_code(
    token_url: &str,
    client_id: &str,
    client_secret: &str,
    code: &str,
    redirect_uri: &str,
    code_verifier: &str,
) -> Result<SlackOauthTokens, ProviderError> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|err| ProviderError::new(format!("slack oauth client: {err}")))?;
    let resp = client
        .post(token_url)
        .form(&[
            ("client_id", client_id),
            ("client_secret", client_secret),
            ("code", code),
            ("redirect_uri", redirect_uri),
            ("code_verifier", code_verifier),
            ("grant_type", "authorization_code"),
        ])
        .send()
        .map_err(|err| ProviderError::new(format!("slack oauth exchange: {err}")))?;
    let status = resp.status();
    let text = resp
        .text()
        .map_err(|err| ProviderError::new(format!("slack oauth body: {err}")))?;
    if !status.is_success() {
        return Err(ProviderError::new(format!(
            "slack oauth HTTP {status}: {text}"
        )));
    }
    #[derive(Debug, Deserialize)]
    struct Wire {
        ok: bool,
        #[serde(default)]
        error: Option<String>,
        #[serde(default)]
        access_token: Option<String>,
        #[serde(default)]
        authed_user: Option<WireUser>,
        #[serde(default)]
        team: Option<WireTeam>,
    }
    #[derive(Debug, Deserialize)]
    struct WireUser {
        id: String,
        #[serde(default)]
        access_token: Option<String>,
    }
    #[derive(Debug, Deserialize)]
    struct WireTeam {
        id: String,
        #[serde(default)]
        name: String,
    }
    let wire: Wire = serde_json::from_str(&text)
        .map_err(|err| ProviderError::new(format!("slack oauth json: {err}")))?;
    if !wire.ok {
        return Err(ProviderError::new(
            wire.error
                .unwrap_or_else(|| "oauth.v2.access failed".into()),
        ));
    }
    let user = wire
        .authed_user
        .ok_or_else(|| ProviderError::new("slack oauth missing authed_user"))?;
    let team = wire
        .team
        .ok_or_else(|| ProviderError::new("slack oauth missing team"))?;
    let access_token = user
        .access_token
        .or(wire.access_token)
        .ok_or_else(|| ProviderError::new("slack oauth missing access_token"))?;
    Ok(SlackOauthTokens {
        access_token,
        team_id: team.id,
        team_name: team.name,
        user_id: user.id,
    })
}

pub fn slack_secret_key(account_id: &AccountId, slack_account_id: &str) -> String {
    format!("slack:{}:{}", account_id.0, slack_account_id)
}

/// Map Slack channel flags to a Hub `ConversationKind` (Spike F / ADR-0011).
///
/// IM → Direct, MPIM / private channel → Group. Public channels return `None`.
pub fn map_slack_conversation_kind(
    is_im: bool,
    is_mpim: bool,
    is_private: bool,
) -> Option<ConversationKind> {
    if is_im {
        Some(ConversationKind::Direct)
    } else if is_mpim || is_private {
        Some(ConversationKind::Group)
    } else {
        None
    }
}

/// Keep Slack **Conversation**s that belong in the Hub inbox (IM / MPIM / private → Direct/Group).
pub fn filter_inbox_conversations(list: &[ConversationSummary]) -> Vec<ConversationSummary> {
    list.iter()
        .filter(|chat| chat.kind.is_stored())
        .cloned()
        .collect()
}

/// In-memory Slack `ChatProvider` for Hub tests (no Web API).
#[derive(Debug)]
pub struct FakeSlackChatProvider {
    pub account_id: AccountId,
    pub health: SessionHealth,
    pub conversations: Vec<ConversationSummary>,
    pub messages: HashMap<String, Vec<ChatLine>>,
    pub sent: Vec<(String, String)>,
    pub send_error: Option<ProviderError>,
    pub list_error: Option<ProviderError>,
    pub mark_read_error: Option<ProviderError>,
}

impl FakeSlackChatProvider {
    pub fn new(account_id: AccountId) -> Self {
        Self {
            account_id,
            health: SessionHealth::Connected,
            conversations: Vec::new(),
            messages: HashMap::new(),
            sent: Vec::new(),
            send_error: None,
            list_error: None,
            mark_read_error: None,
        }
    }
}

impl ChatProvider for FakeSlackChatProvider {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        self.health
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        if let Some(err) = &self.list_error {
            return Err(ProviderError::new(err.message.clone()));
        }
        Ok(filter_inbox_conversations(&self.conversations))
    }

    fn latest_messages(&self, conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        Ok(self
            .messages
            .get(conversation_id)
            .cloned()
            .unwrap_or_default())
    }

    fn send_text(&mut self, conversation_id: &str, text: &str) -> Result<(), ProviderError> {
        if let Some(err) = &self.send_error {
            return Err(ProviderError::new(err.message.clone()));
        }
        if self.health != SessionHealth::Connected {
            return Err(ProviderError::new("Slack Session offline"));
        }
        self.sent
            .push((conversation_id.to_string(), text.to_string()));
        Ok(())
    }

    fn mark_read(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        if let Some(err) = &self.mark_read_error {
            return Err(ProviderError::new(err.message.clone()));
        }
        if let Some(conv) = self
            .conversations
            .iter_mut()
            .find(|c| c.id == conversation_id)
        {
            conv.unread_count = 0;
        }
        Ok(())
    }
}

/// Live Slack Web API `ChatProvider` (Spike F). `api_base` is injectable for mock HTTP in CI.
pub struct SlackHttpChatProvider {
    account_id: AccountId,
    token: String,
    api_base: String,
    context: ContextKind,
    client: reqwest::blocking::Client,
    /// Activity time per Conversation (epoch seconds) from data already fetched. Sorting reads
    /// only this, so the Chats list never asks Slack once per Conversation.
    activity: Arc<Mutex<ConversationActivity>>,
    /// Display names from the last paged `users.list`.
    user_names: Arc<Mutex<HashMap<String, String>>>,
    /// Signed-in Slack user id from `auth.test`.
    signed_in_user_id: Arc<Mutex<Option<String>>>,
    background_inbox: Arc<BackgroundInbox>,
    inbox_enrichment: Arc<Mutex<inbox_enrichment::InboxEnrichment>>,
    now_epoch_secs: Arc<Mutex<Option<i64>>>,
    background_latest: Arc<latest_page::BackgroundLatest>,
}

struct BackgroundInbox {
    running: AtomicBool,
    results: Mutex<VecDeque<Result<Vec<ConversationSummary>, String>>>,
}

impl BackgroundInbox {
    fn new() -> Self {
        Self {
            running: AtomicBool::new(false),
            results: Mutex::new(VecDeque::new()),
        }
    }
}

#[derive(Debug, Deserialize)]
struct SlackPageMeta {
    #[serde(default)]
    next_cursor: Option<String>,
}

#[derive(Debug, Default)]
struct ConversationActivity {
    /// `updated` from the `users.conversations` row, when Slack sent one.
    listed: HashMap<String, i64>,
    /// Newest message `conversations.history` already returned.
    newest_read: HashMap<String, i64>,
}

impl ConversationActivity {
    fn epoch_secs(&self, conversation_id: &str) -> Option<i64> {
        self.listed
            .get(conversation_id)
            .or_else(|| self.newest_read.get(conversation_id))
            .copied()
    }
}

/// App-Level, bot, and rotated Slack tokens are not a classic user **Session**.
pub fn slack_token_refused_at_connect(token: &str) -> bool {
    let token = token.trim();
    token.starts_with("xapp-") || token.starts_with("xoxb-") || token.starts_with("xoxe.")
}

fn slack_token_is_refused_before_list(token: &str) -> bool {
    slack_token_refused_at_connect(token)
}

/// Slack message `ts` (`"1700000000.000100"`) as whole epoch seconds.
fn slack_ts_epoch_secs(ts: &str) -> Option<i64> {
    let ts = ts.parse::<f64>().ok()?;
    if !ts.is_finite() || ts < 0.0 {
        return None;
    }
    Some(ts.trunc() as i64)
}

impl SlackHttpChatProvider {
    pub fn new(account_id: AccountId, token: String, api_base: impl Into<String>) -> Self {
        Self::with_context(account_id, token, api_base, ContextKind::Work)
    }

    pub fn with_context(
        account_id: AccountId,
        token: String,
        api_base: impl Into<String>,
        context: ContextKind,
    ) -> Self {
        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(20))
            .build()
            .expect("reqwest client");
        Self {
            account_id,
            token,
            api_base: api_base.into().trim_end_matches('/').to_string(),
            context,
            client,
            activity: Arc::new(Mutex::new(ConversationActivity::default())),
            user_names: Arc::new(Mutex::new(HashMap::new())),
            signed_in_user_id: Arc::new(Mutex::new(None)),
            background_inbox: Arc::new(BackgroundInbox::new()),
            inbox_enrichment: Arc::new(Mutex::new(inbox_enrichment::InboxEnrichment::default())),
            now_epoch_secs: Arc::new(Mutex::new(None)),
            background_latest: Arc::new(latest_page::BackgroundLatest::new()),
        }
    }

    /// Test clock for the once-a-minute inbox enrichment. Production uses the wall clock.
    pub fn set_now_epoch_secs(&self, now: i64) {
        if let Ok(mut stored) = self.now_epoch_secs.lock() {
            *stored = Some(now);
        }
    }

    /// Team and user ids from `auth.test`. Missing user id is an error, not a **Session**.
    pub fn auth_identity(&self) -> Result<SlackAuthIdentity, ProviderError> {
        let body: AuthTest = self.get_json("auth.test", &[])?;
        if !body.ok {
            return Err(ProviderError::new(
                body.error
                    .filter(|code| !code.is_empty())
                    .unwrap_or_else(|| "not_allowed_token_type".into()),
            ));
        }
        let user_id = body
            .user_id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .ok_or_else(|| ProviderError::new("Slack Session needs reconnect"))?
            .to_string();
        let team_id = body
            .team_id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .ok_or_else(|| ProviderError::new("Slack Session needs reconnect"))?
            .to_string();
        let team_name = body
            .team
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .unwrap_or(team_id.as_str())
            .to_string();
        Ok(SlackAuthIdentity {
            team_id,
            team_name,
            user_id,
        })
    }

    fn get_json<T: for<'de> Deserialize<'de>>(
        &self,
        method: &str,
        params: &[(&str, &str)],
    ) -> Result<T, ProviderError> {
        let mut url = format!("{}/{method}", self.api_base);
        if !params.is_empty() {
            let qs: String = params
                .iter()
                .map(|(k, v)| format!("{}={}", k, urlencoding_lite(v)))
                .collect::<Vec<_>>()
                .join("&");
            url.push('?');
            url.push_str(&qs);
        }
        let resp = self
            .client
            .get(&url)
            .header("Authorization", format!("Bearer {}", self.token))
            .send()
            .map_err(|err| ProviderError::new(format!("slack {method}: {err}")))?;
        let status = resp.status();
        let text = resp
            .text()
            .map_err(|err| ProviderError::new(format!("slack {method} body: {err}")))?;
        if !status.is_success() {
            return Err(ProviderError::new(format!(
                "slack {method} HTTP {status}: {text}"
            )));
        }
        serde_json::from_str(&text)
            .map_err(|err| ProviderError::new(format!("slack {method} json: {err}")))
    }

    fn post_form<T: for<'de> Deserialize<'de>>(
        &self,
        method: &str,
        params: &[(&str, &str)],
    ) -> Result<T, ProviderError> {
        let url = format!("{}/{method}", self.api_base);
        let resp = self
            .client
            .post(&url)
            .header("Authorization", format!("Bearer {}", self.token))
            .form(params)
            .send()
            .map_err(|err| ProviderError::new(format!("slack {method}: {err}")))?;
        let status = resp.status();
        let text = resp
            .text()
            .map_err(|err| ProviderError::new(format!("slack {method} body: {err}")))?;
        if !status.is_success() {
            return Err(ProviderError::new(format!(
                "slack {method} HTTP {status}: {text}"
            )));
        }
        serde_json::from_str(&text)
            .map_err(|err| ProviderError::new(format!("slack {method} json: {err}")))
    }

    fn page_users_list(&self) -> Result<(), ProviderError> {
        #[derive(Debug, Deserialize)]
        struct UsersResp {
            ok: bool,
            #[serde(default)]
            error: Option<String>,
            #[serde(default)]
            members: Vec<WireUserMember>,
            #[serde(default)]
            response_metadata: Option<SlackPageMeta>,
        }
        #[derive(Debug, Deserialize)]
        struct WireUserMember {
            id: String,
            #[serde(default)]
            name: String,
            #[serde(default)]
            real_name: Option<String>,
            #[serde(default)]
            profile: Option<WireUserProfile>,
        }
        #[derive(Debug, Deserialize)]
        struct WireUserProfile {
            #[serde(default)]
            display_name: Option<String>,
            #[serde(default)]
            real_name: Option<String>,
        }

        let mut names = HashMap::new();
        let mut cursor = String::new();
        loop {
            let mut params = vec![("limit", "200")];
            if !cursor.is_empty() {
                params.push(("cursor", cursor.as_str()));
            }
            let listed: UsersResp = self.get_json("users.list", &params)?;
            if !listed.ok {
                return Err(ProviderError::new(
                    listed.error.unwrap_or_else(|| "users.list failed".into()),
                ));
            }
            for member in listed.members {
                let title = member
                    .profile
                    .as_ref()
                    .and_then(|profile| {
                        profile
                            .display_name
                            .as_deref()
                            .map(str::trim)
                            .filter(|name| !name.is_empty())
                            .or_else(|| {
                                profile
                                    .real_name
                                    .as_deref()
                                    .map(str::trim)
                                    .filter(|name| !name.is_empty())
                            })
                    })
                    .or_else(|| {
                        member
                            .real_name
                            .as_deref()
                            .map(str::trim)
                            .filter(|name| !name.is_empty())
                    })
                    .unwrap_or(member.name.as_str())
                    .to_string();
                if !title.is_empty() {
                    names.insert(member.id, title);
                }
            }
            cursor = listed
                .response_metadata
                .and_then(|meta| meta.next_cursor)
                .unwrap_or_default();
            if cursor.is_empty() {
                break;
            }
        }
        if let Ok(mut cached) = self.user_names.lock() {
            *cached = names;
        }
        Ok(())
    }

    fn cached_name(&self, user_id: &str) -> Option<String> {
        self.user_names
            .lock()
            .ok()
            .and_then(|names| names.get(user_id).cloned())
            .filter(|name| !name.is_empty())
    }

    fn participant_name(&self, user_id: &str) -> String {
        self.cached_name(user_id)
            .unwrap_or_else(|| user_id.to_string())
    }

    fn signed_in_user(&self) -> Result<String, ProviderError> {
        if let Ok(stored) = self.signed_in_user_id.lock()
            && let Some(user_id) = stored.as_ref().filter(|id| !id.is_empty())
        {
            return Ok(user_id.clone());
        }
        let identity = self.auth_identity()?;
        if let Ok(mut stored) = self.signed_in_user_id.lock() {
            *stored = Some(identity.user_id.clone());
        }
        Ok(identity.user_id)
    }

    fn conversation_member_ids(&self, conversation_id: &str) -> Result<Vec<String>, ProviderError> {
        #[derive(Debug, Deserialize)]
        struct MembersResp {
            ok: bool,
            #[serde(default)]
            error: Option<String>,
            #[serde(default)]
            members: Vec<String>,
            #[serde(default)]
            response_metadata: Option<SlackPageMeta>,
        }
        let mut members = Vec::new();
        let mut cursor = String::new();
        loop {
            let mut params = vec![("channel", conversation_id), ("limit", "200")];
            if !cursor.is_empty() {
                params.push(("cursor", cursor.as_str()));
            }
            let listed: MembersResp = self.get_json("conversations.members", &params)?;
            if !listed.ok {
                return Err(ProviderError::new(
                    listed
                        .error
                        .unwrap_or_else(|| "conversations.members failed".into()),
                ));
            }
            members.extend(listed.members);
            cursor = listed
                .response_metadata
                .and_then(|meta| meta.next_cursor)
                .unwrap_or_default();
            if cursor.is_empty() {
                break;
            }
        }
        Ok(members)
    }

    fn mpim_title(
        &self,
        conversation_id: &str,
        fallback_name: &str,
    ) -> Result<String, ProviderError> {
        let signed_in = self.signed_in_user()?;
        let names: Vec<String> = self
            .conversation_member_ids(conversation_id)?
            .into_iter()
            .filter(|id| id != &signed_in)
            .map(|id| self.participant_name(&id))
            .collect();
        if names.is_empty() {
            if fallback_name.is_empty() {
                Ok(conversation_id.to_string())
            } else {
                Ok(fallback_name.to_string())
            }
        } else {
            Ok(names.join(", "))
        }
    }
}

fn urlencoding_lite(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for b in raw.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[derive(Debug, Deserialize)]
struct SlackOk {
    ok: bool,
    #[serde(default)]
    error: Option<String>,
}

/// Non-secret identity from Slack `auth.test`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlackAuthIdentity {
    pub team_id: String,
    pub team_name: String,
    pub user_id: String,
}

#[derive(Debug, Deserialize)]
struct AuthTest {
    ok: bool,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    user_id: Option<String>,
    #[serde(default)]
    team_id: Option<String>,
    #[serde(default)]
    team: Option<String>,
}

impl ChatProvider for SlackHttpChatProvider {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn session_health(&self) -> SessionHealth {
        match self.get_json::<AuthTest>("auth.test", &[]) {
            Ok(body)
                if body.ok
                    && body
                        .user_id
                        .as_deref()
                        .is_some_and(|id| !id.trim().is_empty()) =>
            {
                if let (Some(user_id), Ok(mut stored)) =
                    (body.user_id, self.signed_in_user_id.lock())
                {
                    *stored = Some(user_id);
                }
                SessionHealth::Connected
            }
            _ => SessionHealth::Offline,
        }
    }

    fn list_conversations(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        if slack_token_is_refused_before_list(&self.token) {
            return Err(ProviderError::new(
                "Slack Session needs a classic user token",
            ));
        }
        #[derive(Debug, Deserialize)]
        struct ListResp {
            ok: bool,
            #[serde(default)]
            error: Option<String>,
            #[serde(default)]
            channels: Vec<WireChannel>,
            #[serde(default)]
            response_metadata: Option<SlackPageMeta>,
        }
        #[derive(Debug, Deserialize)]
        struct WireChannel {
            id: String,
            #[serde(default)]
            name: String,
            #[serde(default)]
            is_im: bool,
            #[serde(default)]
            is_mpim: bool,
            #[serde(default)]
            is_private: bool,
            #[serde(default)]
            user: Option<String>,
            #[serde(default)]
            unread_count_display: u32,
            /// Epoch milliseconds of the Conversation's last update.
            #[serde(default)]
            updated: Option<i64>,
        }

        let mut channels = Vec::new();
        let mut cursor = String::new();
        loop {
            let mut params = vec![
                ("types", "im,mpim,private_channel"),
                ("exclude_archived", "true"),
                ("limit", "200"),
            ];
            if !cursor.is_empty() {
                params.push(("cursor", cursor.as_str()));
            }
            let listed: ListResp = self.get_json("users.conversations", &params)?;
            if !listed.ok {
                return Err(ProviderError::new(
                    listed
                        .error
                        .unwrap_or_else(|| "users.conversations failed".into()),
                ));
            }
            channels.extend(listed.channels);
            cursor = listed
                .response_metadata
                .and_then(|meta| meta.next_cursor)
                .unwrap_or_default();
            if cursor.is_empty() {
                break;
            }
        }
        self.page_users_list()?;
        let mut out = Vec::new();
        let mut listed_activity = HashMap::new();
        for ch in channels {
            if let Some(ms) = ch.updated.filter(|ms| *ms > 0) {
                listed_activity.insert(ch.id.clone(), ms / 1000);
            }
            let Some(kind) = map_slack_conversation_kind(ch.is_im, ch.is_mpim, ch.is_private)
            else {
                continue;
            };
            let title = if ch.is_im {
                let other = ch.user.unwrap_or_else(|| ch.name.clone());
                self.participant_name(&other)
            } else if ch.is_mpim {
                self.mpim_title(&ch.id, &ch.name)?
            } else if ch.name.is_empty() {
                ch.id.clone()
            } else {
                ch.name
            };
            out.push(ConversationSummary {
                id: ch.id,
                account_id: self.account_id.clone(),
                context: self.context,
                kind,
                title,
                unread_count: ch.unread_count_display,
                latest_line: String::new(),
                latest_from_self: false,
                presence: None,
                direct_participant_email: None,
                direct_participant_id: None,
            });
        }
        if let Ok(mut activity) = self.activity.lock() {
            activity.listed = listed_activity;
        }
        Ok(filter_inbox_conversations(&out))
    }

    fn latest_message_epoch_secs(&self, conversation_id: &str) -> Option<i64> {
        self.activity.lock().ok()?.epoch_secs(conversation_id)
    }

    fn latest_messages(&self, conversation_id: &str) -> Result<Vec<ChatLine>, ProviderError> {
        #[derive(Debug, Deserialize)]
        struct HistResp {
            ok: bool,
            #[serde(default)]
            error: Option<String>,
            #[serde(default)]
            messages: Vec<WireMsg>,
        }
        #[derive(Debug, Deserialize)]
        struct WireMsg {
            #[serde(default)]
            ts: String,
            #[serde(default)]
            text: String,
            #[serde(default)]
            user: Option<String>,
            #[serde(default)]
            username: Option<String>,
            #[serde(default)]
            files: Vec<serde_json::Value>,
            #[serde(default)]
            reactions: Vec<reactions::WireReaction>,
            /// Who edited it and when; only an edited message has one.
            #[serde(default)]
            edited: Option<serde::de::IgnoredAny>,
            #[serde(default)]
            blocks: Vec<edit::WireBlock>,
            #[serde(default)]
            subtype: Option<String>,
        }
        let hist: HistResp = self.get_json(
            "conversations.history",
            &[("channel", conversation_id), ("limit", "50")],
        )?;
        if !hist.ok {
            return Err(ProviderError::new(
                hist.error
                    .unwrap_or_else(|| "conversations.history failed".into()),
            ));
        }
        let newest = hist
            .messages
            .iter()
            .filter_map(|m| slack_ts_epoch_secs(&m.ts))
            .max();
        if let (Some(secs), Ok(mut activity)) = (newest, self.activity.lock()) {
            activity
                .newest_read
                .insert(conversation_id.to_string(), secs);
        }
        let signed_in = if hist
            .messages
            .iter()
            .any(|message| message.user.as_deref().is_some_and(|id| !id.is_empty()))
        {
            self.signed_in_user().ok()
        } else {
            None
        };
        Ok(hist
            .messages
            .into_iter()
            .rev()
            // What is left of a deleted message that has replies.
            .filter(|m| m.subtype.as_deref() != Some("tombstone"))
            .map(|m| {
                // Words a user typed or sent with a file, not a notice Slack wrote for them.
                let delete_locked = !matches!(
                    m.subtype.as_deref(),
                    None | Some("file_share" | "thread_broadcast" | "me_message")
                );
                // A message without words (a file alone) has nothing an edit could start from.
                // With a file or any subtype, Slack's rules are unclear: no edit.
                let edit_locked = m.text.is_empty()
                    || !m.files.is_empty()
                    || m.subtype.is_some()
                    || edit::loses_as_plain_text(&m.text)
                    || edit::loses_blocks(&m.blocks);
                let text = if m.text.is_empty() && !m.files.is_empty() {
                    SLACK_FILE_LATEST_LINE.to_string()
                } else {
                    m.text
                };
                let (split, links) = markup::readable_message(&text, |user| self.cached_name(user));
                let sender_name = if let Some(user) = m.user.as_deref().filter(|id| !id.is_empty())
                {
                    Some(self.participant_name(user))
                } else {
                    Some(
                        m.username
                            .as_deref()
                            .map(str::trim)
                            .filter(|name| !name.is_empty())
                            .unwrap_or("Bot")
                            .to_string(),
                    )
                };
                let from_self = m
                    .user
                    .as_deref()
                    .is_some_and(|user| signed_in.as_deref() == Some(user));
                let sent_epoch_secs = slack_ts_epoch_secs(&m.ts);
                ChatLine {
                    root_id: None,
                    id: m.ts,
                    body: split.text,
                    links,
                    parts: {
                        let mut parts = split.code_blocks;
                        parts.extend(reactions::reaction_parts(m.reactions));
                        parts
                    },
                    edited: m.edited.is_some(),
                    edit_locked,
                    own_text: None,
                    delete_locked,
                    deleted: false,
                    from_self,
                    sender_id: m.user,
                    sender_name,
                    sent_epoch_secs,
                }
            })
            .collect())
    }

    fn send_text(&mut self, conversation_id: &str, text: &str) -> Result<(), ProviderError> {
        let posted: SlackOk = self.post_form(
            "chat.postMessage",
            &[("channel", conversation_id), ("text", &edit::escape(text))],
        )?;
        if !posted.ok {
            return Err(ProviderError::new(
                posted
                    .error
                    .unwrap_or_else(|| "chat.postMessage failed".into()),
            ));
        }
        Ok(())
    }

    fn mark_read(&mut self, conversation_id: &str) -> Result<(), ProviderError> {
        let marked: SlackOk = self.post_form(
            "conversations.mark",
            &[("channel", conversation_id), ("ts", "9999999999.000000")],
        )?;
        if !marked.ok {
            return Err(ProviderError::new(
                marked
                    .error
                    .unwrap_or_else(|| "conversations.mark failed".into()),
            ));
        }
        Ok(())
    }

    fn message_action_support(&self) -> MessageActionSupport {
        MessageActionSupport {
            edit: true,
            delete: true,
            react: true,
            ..MessageActionSupport::default()
        }
    }

    fn edit_message(
        &mut self,
        conversation_id: &str,
        message_id: &str,
        text: &str,
    ) -> Result<(), ProviderError> {
        self.post_update(conversation_id, message_id, text)
    }

    fn soft_delete_message(
        &mut self,
        conversation_id: &str,
        message_id: &str,
    ) -> Result<(), ProviderError> {
        self.post_delete(conversation_id, message_id)
    }

    fn add_reaction(
        &mut self,
        conversation_id: &str,
        message_id: &str,
        reaction: &str,
    ) -> Result<(), ProviderError> {
        self.post_reaction(conversation_id, message_id, reaction)
    }

    fn begin_background_inbox_refresh(&self) -> bool {
        if self.background_inbox.running.swap(true, Ordering::AcqRel) {
            return true;
        }
        let worker = self.worker_clone();
        let background = Arc::clone(&self.background_inbox);
        std::thread::spawn(move || {
            match worker.list_conversations() {
                Ok(listed) => {
                    let previewed = worker.preview_listed_inbox(listed);
                    background
                        .results
                        .lock()
                        .expect("Slack-Inbox")
                        .push_back(Ok(previewed.clone()));
                    if worker.enrichment_is_due() {
                        let enriched = worker.enrich_or_reuse_inbox(previewed);
                        background
                            .results
                            .lock()
                            .expect("Slack-Inbox")
                            .push_back(Ok(enriched));
                    }
                }
                Err(err) => {
                    background
                        .results
                        .lock()
                        .expect("Slack-Inbox")
                        .push_back(Err(err.message));
                }
            }
            background.running.store(false, Ordering::Release);
        });
        true
    }

    fn background_inbox_refresh_pending(&self) -> bool {
        self.background_inbox.running.load(Ordering::Acquire)
            || !self
                .background_inbox
                .results
                .lock()
                .expect("Slack-Inbox")
                .is_empty()
    }

    fn take_background_inbox_refresh(
        &self,
    ) -> Option<Result<Vec<ConversationSummary>, ProviderError>> {
        self.background_inbox
            .results
            .lock()
            .expect("Slack-Inbox")
            .pop_front()
            .map(|result| result.map_err(ProviderError::new))
    }

    fn begin_background_latest_messages(&self, conversation_id: &str) -> bool {
        self.begin_latest_page_refresh(conversation_id)
    }

    fn take_background_latest_messages(
        &self,
    ) -> Option<(String, Result<Vec<ChatLine>, ProviderError>)> {
        self.take_latest_page_refresh()
    }

    fn detached_inbox(&self) -> Option<Box<dyn ChatProvider + Send>> {
        Some(Box::new(self.worker_clone()))
    }
}
