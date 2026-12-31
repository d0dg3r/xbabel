use super::*;

/// Live Org directory seam used by [`TeamsOrgLibraryChat`] when connected to a live Session/transport.
pub trait OrgLiveDirectoryTransport: Send + Sync {
    fn search_directory_people(
        &self,
        runtime: &tokio::runtime::Handle,
        account_id: &AccountId,
        query: &str,
    ) -> Result<Vec<DirectoryPerson>, ProviderError>;

    fn open_directory_person(
        &self,
        runtime: &tokio::runtime::Handle,
        person: &DirectoryPerson,
    ) -> Result<(ConversationSummary, Participant), ProviderError>;

    /// Presence of one direct counterpart, `None` when Teams knows none. The id is the object id,
    /// not a mail address.
    fn lookup_participant_presence(
        &self,
        _runtime: &tokio::runtime::Handle,
        _participant_id: &str,
    ) -> Result<Option<xbabel_core::PresenceStatus>, ProviderError> {
        Err(ProviderError::unsupported("lookup_participant_presence"))
    }

    /// Fetch authenticated or public inline media bytes (image/GIF) for a message part.
    fn fetch_media_bytes(
        &self,
        _runtime: &tokio::runtime::Handle,
        _url: &str,
    ) -> Result<Vec<u8>, ProviderError> {
        Err(ProviderError::unsupported("fetch_media_bytes"))
    }

    /// Puts the recording of a voice message into the media store of Teams, readable by the
    /// members of the **Conversation**; answers its address.
    fn upload_voice(
        &self,
        _runtime: &tokio::runtime::Handle,
        _conversation_id: &str,
        _bytes: &[u8],
    ) -> Result<String, ProviderError> {
        Err(ProviderError::unsupported("send_voice"))
    }

    /// Answers a **Conversation** somebody new started.
    fn answer_chat_request(
        &self,
        _runtime: &tokio::runtime::Handle,
        _answer: ChatRequestAnswer,
    ) -> Result<(), ProviderError> {
        Err(ProviderError::unsupported("answer_chat_request"))
    }
}

/// What the user said to a **Conversation** somebody new started.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChatRequestAnswer {
    AcceptPerson {
        person_id: String,
    },
    /// Teams accepts a Group or meeting chat for the signed-in user, not for a person.
    AcceptGroup {
        conversation_id: String,
        own_user_id: String,
    },
    Block {
        person_id: String,
    },
}

#[derive(Clone, Default)]
pub(super) struct CarriedDirectorySearch {
    pub(super) query: String,
    pub(super) people: Vec<DirectoryPerson>,
}

impl CarriedDirectorySearch {
    fn apply(&mut self, query: &str, fresh: Vec<DirectoryPerson>) -> Vec<DirectoryPerson> {
        let kept = retain_directory_people(&self.query, &self.people, query, fresh);
        self.query = query.to_owned();
        self.people = kept.clone();
        kept
    }
}

/// A longer address keeps a **DirectoryPerson** already returned for its prefix when the new lookup is empty.
pub(super) fn retain_directory_people(
    previous_query: &str,
    previous: &[DirectoryPerson],
    query: &str,
    mut fresh: Vec<DirectoryPerson>,
) -> Vec<DirectoryPerson> {
    let previous_query = previous_query.trim();
    let query = query.trim();
    if fresh.is_empty()
        && !previous_query.is_empty()
        && query.len() > previous_query.len()
        && query
            .to_lowercase()
            .starts_with(&previous_query.to_lowercase())
    {
        for person in previous {
            if fresh.iter().any(|existing| existing.id == person.id) {
                continue;
            }
            if directory_person_still_matches(person, query) {
                fresh.push(person.clone());
            }
        }
    }
    fresh
}

pub(super) fn directory_person_still_matches(person: &DirectoryPerson, query: &str) -> bool {
    let query = query.to_lowercase();
    person
        .email
        .as_deref()
        .is_some_and(|email| email.to_lowercase().starts_with(&query))
}

/// Live Org directory transport backed by chatsvc `SubstrateSearch` and `ThreadMembers`.
pub struct OrgChatsvcDirectoryTransport<T> {
    transport: T,
    identity: SearchIdentity,
    my_user_id: String,
    region: String,
    carried: Mutex<CarriedDirectorySearch>,
}

impl<T> OrgChatsvcDirectoryTransport<T> {
    pub fn new(
        transport: T,
        identity: SearchIdentity,
        my_user_id: impl Into<String>,
        region: impl Into<String>,
    ) -> Self {
        Self {
            transport,
            identity,
            my_user_id: my_user_id.into(),
            region: region.into(),
            carried: Mutex::new(CarriedDirectorySearch::default()),
        }
    }
}

impl<T> OrgLiveDirectoryTransport for OrgChatsvcDirectoryTransport<T>
where
    T: CsaTransport + MessageTransport + Clone + Send + Sync + 'static,
{
    fn search_directory_people(
        &self,
        runtime: &tokio::runtime::Handle,
        account_id: &AccountId,
        query: &str,
    ) -> Result<Vec<DirectoryPerson>, ProviderError> {
        let transport = self.transport.clone();
        let identity = self.identity.clone();
        let account_id = account_id.clone();
        let query = query.to_owned();
        let searched = query.clone();
        let fresh = run_on_runtime(runtime, move || async move {
            search_org_directory_people(transport, &account_id, identity, &searched).await
        })?;
        Ok(self
            .carried
            .lock()
            .expect("directory search")
            .apply(&query, fresh))
    }

    fn open_directory_person(
        &self,
        runtime: &tokio::runtime::Handle,
        person: &DirectoryPerson,
    ) -> Result<(ConversationSummary, Participant), ProviderError> {
        let transport = self.transport.clone();
        let person = person.clone();
        let my_user_id = self.my_user_id.clone();
        let region = self.region.clone();
        run_on_runtime(runtime, move || async move {
            open_org_directory_person(transport, &person, &my_user_id, &region).await
        })
    }
}

/// Live Org directory transport backed by a live `session::Session` (`SubstrateSearch` + `ThreadMembers`).
pub struct OrgSessionDirectoryTransport {
    session: session::Session,
    identity: SearchIdentity,
    carried: Mutex<CarriedDirectorySearch>,
}

impl OrgSessionDirectoryTransport {
    pub fn new(session: session::Session, identity: SearchIdentity) -> Self {
        Self {
            session,
            identity,
            carried: Mutex::new(CarriedDirectorySearch::default()),
        }
    }
}

impl OrgLiveDirectoryTransport for OrgSessionDirectoryTransport {
    fn search_directory_people(
        &self,
        runtime: &tokio::runtime::Handle,
        account_id: &AccountId,
        query: &str,
    ) -> Result<Vec<DirectoryPerson>, ProviderError> {
        let session = self.session.clone();
        let identity = self.identity.clone();
        let account_id = account_id.clone();
        let query = query.to_owned();
        let searched = query.clone();
        let fresh = run_on_runtime(runtime, move || async move {
            search_org_directory_people_for_session(&session, &account_id, identity, &searched)
                .await
        })?;
        Ok(self
            .carried
            .lock()
            .expect("directory search")
            .apply(&query, fresh))
    }

    fn open_directory_person(
        &self,
        runtime: &tokio::runtime::Handle,
        person: &DirectoryPerson,
    ) -> Result<(ConversationSummary, Participant), ProviderError> {
        let session = self.session.clone();
        let my_user_id = self.identity.user_id.clone();
        let person = person.clone();
        run_on_runtime(runtime, move || async move {
            open_org_directory_person_for_session(&session, &person, &my_user_id).await
        })
    }

    fn lookup_participant_presence(
        &self,
        runtime: &tokio::runtime::Handle,
        participant_id: &str,
    ) -> Result<Option<xbabel_core::PresenceStatus>, ProviderError> {
        let session = self.session.clone();
        let participant_id = participant_id.to_owned();
        run_on_runtime(runtime, move || async move {
            let mut presence = crate::org_presence::TeamsOrgLibraryPresence::connected(
                AccountId("presence".into()),
                xbabel_core::PresenceStatus::Offline,
            );
            presence
                .lookup_open_direct(
                    chatsvc::cards::SessionCardTransport::new(&session),
                    &participant_id,
                )
                .await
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
            // A recording answers only with the token of the page, a picture with its cookies.
            if chatsvc::is_ams_object_url(&url) && url.ends_with("/views/audio") {
                let recording = chatsvc::ams::Ams::new(&session).download_image(&url).await;
                return recording
                    .map(|recording| recording.bytes)
                    .map_err(|_| ProviderError::new("Sprachnachricht nicht geladen"));
            }
            fetch_session_media_bytes(&session, session::App::Teams, &url).await
        })
    }

    fn upload_voice(
        &self,
        runtime: &tokio::runtime::Handle,
        conversation_id: &str,
        bytes: &[u8],
    ) -> Result<String, ProviderError> {
        let session = self.session.clone();
        let (conversation_id, bytes) = (conversation_id.to_owned(), bytes.to_vec());
        run_on_runtime(runtime, move || async move {
            chatsvc::ams::Ams::new(&session)
                .upload_voice(&conversation_id, &bytes, crate::voice_message::FILE_NAME)
                .await
                .map(|recording| recording.url)
                .map_err(|err| ProviderError::new(err.to_string()))
        })
    }

    fn answer_chat_request(
        &self,
        runtime: &tokio::runtime::Handle,
        answer: ChatRequestAnswer,
    ) -> Result<(), ProviderError> {
        let session = self.session.clone();
        run_on_runtime(runtime, move || async move {
            let requests = chatsvc::ChatRequests::new(&session);
            match &answer {
                ChatRequestAnswer::AcceptPerson { person_id } => {
                    requests.accept_person(person_id).await
                }
                ChatRequestAnswer::AcceptGroup {
                    conversation_id,
                    own_user_id,
                } => requests.accept_group(conversation_id, own_user_id).await,
                ChatRequestAnswer::Block { person_id } => requests.block(person_id).await,
            }
            .map_err(|err| ProviderError::new(err.to_string()))
        })
    }
}

/// Fetch authenticated or public inline media bytes through the isolated Chromium session page
/// so cookies stay inside Chromium (ADR-0004). Capped at 8 MiB.
pub(crate) async fn fetch_session_media_bytes(
    session: &session::Session,
    app: session::App,
    url: &str,
) -> Result<Vec<u8>, ProviderError> {
    if !url.starts_with("https://") {
        return Err(ProviderError::new("Medien-URL muss HTTPS verwenden"));
    }
    const SCRIPT: &str = r#"
        const url = args.url;
        let resp = null;
        try {
          resp = await fetch(url, { credentials: 'include' });
        } catch (e) {
          resp = null;
        }
        if (!resp || !resp.ok) {
          try {
            const pub = await fetch(url, { credentials: 'omit' });
            if (pub && pub.ok) resp = pub;
          } catch (e) {}
        }
        if (!resp || !resp.ok) {
          return { status: resp ? resp.status : 0, b64: '' };
        }
        const buf = await resp.arrayBuffer();
        if (buf.byteLength === 0 || buf.byteLength > 8 * 1024 * 1024) {
          return { status: 413, b64: '' };
        }
        const bytes = new Uint8Array(buf);
        let binary = '';
        const chunk = 0x8000;
        for (let i = 0; i < bytes.length; i += chunk) {
          binary += String.fromCharCode.apply(null, bytes.subarray(i, i + chunk));
        }
        return { status: resp.status, b64: btoa(binary) };
    "#;
    let answer = session
        .run_page_script(app, SCRIPT, &json!({ "url": url }), false)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let status = answer.get("status").and_then(Value::as_u64).unwrap_or(0);
    let b64 = answer.get("b64").and_then(Value::as_str).unwrap_or("");
    if !(200..300).contains(&status) || b64.is_empty() {
        return Err(ProviderError::new(format!(
            "Medienabruf fehlgeschlagen (HTTP {status})"
        )));
    }
    decode_base64(b64).ok_or_else(|| ProviderError::new("Ungültige Base64-Medienantwort"))
}

#[derive(Clone)]
pub(super) struct OrgLiveDirectoryHandle {
    pub(super) runtime: tokio::runtime::Handle,
    pub(super) transport: Arc<dyn OrgLiveDirectoryTransport>,
}

impl std::fmt::Debug for OrgLiveDirectoryHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OrgLiveDirectoryHandle")
            .finish_non_exhaustive()
    }
}

pub(super) type OrgPageSend =
    dyn Fn(Request) -> Pin<Box<dyn Future<Output = chatsvc::Result<ApiResponse>>>> + Send + Sync;

/// Chatsvc transport kept for «Weitere laden…». The first page does not follow `backwardLink`.
#[derive(Clone)]
pub(super) struct OrgPageTransport {
    pub(super) send: Arc<OrgPageSend>,
}

impl std::fmt::Debug for OrgPageTransport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("OrgPageTransport")
    }
}

impl MessageTransport for OrgPageTransport {
    async fn send(&self, request: Request) -> chatsvc::Result<ApiResponse> {
        (self.send)(request).await
    }
}

pub(super) fn capture_page_transport<T>(transport: T) -> OrgPageTransport
where
    T: MessageTransport + Clone + Send + Sync + 'static,
{
    OrgPageTransport {
        send: Arc::new(move |request| {
            let transport = transport.clone();
            Box::pin(async move { transport.send(request).await })
        }),
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct ConversationListFlags {
    pub(super) pinned: bool,
    pub(super) muted: bool,
    pub(super) hidden: bool,
    /// Somebody new started it, and the user has not answered yet.
    pub(super) request: bool,
}

pub(super) struct OrgFirstPage {
    pub(super) summaries: Vec<ConversationSummary>,
    pub(super) next_url: Option<String>,
    pub(super) activity: Vec<(String, i64)>,
    pub(super) list_flags: HashMap<String, ConversationListFlags>,
    /// `None` when the provider does not follow the Favorites folder or its read failed.
    pub(super) favorites: Option<HashSet<String>>,
    /// `None` when the provider does not follow the activity feed.
    pub(super) mentioned: Option<Vec<String>>,
}

#[derive(Debug)]
pub(super) struct OrgPagingState {
    pub(super) next_url: Option<String>,
    pub(super) pages_loaded: u32,
    pub(super) conversations: Vec<ConversationSummary>,
    /// Older pages already walked. The newest page stays in `conversations`.
    pub(super) older: Vec<ConversationSummary>,
    pub(super) activity: HashMap<String, i64>,
    pub(super) list_flags: HashMap<String, ConversationListFlags>,
    /// Teams Favorites folder ids once the provider follows the folder (`org_listing.rs`).
    pub(super) favorites: Option<HashSet<String>>,
    /// Rows the activity feed names once the provider follows the feed (`org_listing.rs`).
    pub(super) mentioned: Option<Vec<String>>,
}

#[derive(Debug)]
pub(super) struct OrgBackgroundInbox {
    pub(super) running: AtomicBool,
    pub(super) result: Mutex<Option<Result<Vec<ConversationSummary>, String>>>,
}

#[derive(Debug, Default)]
pub(super) struct OrgBackgroundPresence {
    pub(super) result: Mutex<Vec<FinishedDirectPresence>>,
    pub(super) inflight: Mutex<HashSet<String>>,
}

pub(super) type FetchedMediaEntry = (String, Result<Vec<u8>, String>);

#[derive(Debug, Default)]
pub(super) struct OrgBackgroundMedia {
    pub(super) result: Mutex<Vec<FetchedMediaEntry>>,
    pub(super) started: Mutex<HashSet<String>>,
}

#[derive(Debug)]
pub(super) struct FinishedDirectPresence {
    pub(super) participant_id: String,
    pub(super) presence: Option<xbabel_core::PresenceStatus>,
}

#[derive(Debug)]
pub(super) struct FinishedDirectorySearch {
    pub(super) query: String,
    pub(super) people: Result<Vec<DirectoryPerson>, String>,
}

#[derive(Debug)]
pub(super) struct OrgBackgroundDirectory {
    pub(super) running: AtomicBool,
    pub(super) generation: AtomicU64,
    pub(super) result: Mutex<Option<FinishedDirectorySearch>>,
}

impl Default for OrgBackgroundDirectory {
    fn default() -> Self {
        Self {
            running: AtomicBool::new(false),
            generation: AtomicU64::new(0),
            result: Mutex::new(None),
        }
    }
}

impl Default for OrgBackgroundInbox {
    fn default() -> Self {
        Self {
            running: AtomicBool::new(false),
            result: Mutex::new(None),
        }
    }
}

/// The background archive walk's slot: running, then the finished walk until the tick takes it.
#[derive(Debug, Default)]
pub(super) struct OrgBackgroundWalk {
    pub(super) running: AtomicBool,
    pub(super) result: Mutex<Option<xbabel_core::ArchiveWalk>>,
}

#[derive(Clone, Debug)]
pub(super) struct OrgPaging {
    pub(super) transport: OrgPageTransport,
    pub(super) runtime: tokio::runtime::Handle,
    pub(super) region: String,
    /// The background archive walk (`org_listing.rs`); its pages move `state`'s cursor.
    pub(super) archive_walk: Arc<OrgBackgroundWalk>,
    pub(super) state: Arc<Mutex<OrgPagingState>>,
}

pub(crate) fn run_on_runtime<Make, F, T>(handle: &tokio::runtime::Handle, make_future: Make) -> T
where
    Make: FnOnce() -> F + Send + 'static,
    F: Future<Output = T>,
    T: Send + 'static,
{
    if tokio::runtime::Handle::try_current().is_ok() {
        let handle = handle.clone();
        std::thread::spawn(move || handle.block_on(make_future()))
            .join()
            .expect("live teams worker thread panicked")
    } else {
        handle.block_on(make_future())
    }
}

/// Opening an Org **DirectoryPerson** creates a 1:1 **Conversation** with a **Participant** using a live `session::Session`.
pub async fn open_org_directory_person_for_session(
    session: &session::Session,
    person: &DirectoryPerson,
    my_user_id: &str,
) -> Result<(ConversationSummary, Participant), ProviderError> {
    let members = ThreadMembers::new(session);
    let conversation_id = members
        .create_one_to_one(&[my_user_id.to_owned(), person.id.clone()])
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    Ok(direct_org_conversation(conversation_id, person))
}

/// Resolve the live Org user & tenant identity (`SearchIdentity`, display name) over Graph.
/// A tenant that does not grant Graph `User.Read` to the Teams web app falls back to the
/// Teams middle-tier tenant list, which carries the same user and tenant ids.
pub async fn resolve_org_search_identity(
    session: &session::Session,
) -> Result<(SearchIdentity, String), ProviderError> {
    let scope = session::Scope::graph("User.Read");
    let me = match session
        .request(
            session::Method::Get,
            "https://graph.microsoft.com/v1.0/me?$select=id,displayName",
            &scope,
            None,
        )
        .await
    {
        Ok(me) => me,
        Err(graph_err) => {
            return teams_tenant_identity(session)
                .await
                .map_err(|_| ProviderError::new(graph_err.to_string()));
        }
    };
    let user_id = me
        .body
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
        .ok_or_else(|| ProviderError::new("Org /me antwortet ohne Benutzer-ID"))?
        .to_owned();
    let display_name = me
        .body
        .get("displayName")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let tenant_id = if let Some(tenant) = session.tenant() {
        tenant.to_owned()
    } else {
        let org = session
            .request(
                session::Method::Get,
                "https://graph.microsoft.com/v1.0/organization?$select=id",
                &scope,
                None,
            )
            .await
            .map_err(|err| ProviderError::new(err.to_string()))?;
        org.body
            .pointer("/value/0/id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
            .ok_or_else(|| ProviderError::new("Org /organization antwortet ohne Tenant-ID"))?
            .to_owned()
    };
    Ok((SearchIdentity { user_id, tenant_id }, display_name))
}

pub(super) async fn teams_tenant_identity(
    session: &session::Session,
) -> Result<(SearchIdentity, String), ProviderError> {
    let tenants = session
        .request(
            session::Method::Get,
            "https://teams.cloud.microsoft/api/mt/emea/beta/users/tenants",
            &session::token_plane::TokenPlane::work_spaces_scope(),
            None,
        )
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let home = tenants
        .body
        .as_array()
        .into_iter()
        .flatten()
        .find(|row| match session.tenant() {
            Some(tenant) => row["tenantId"]
                .as_str()
                .is_some_and(|id| id.eq_ignore_ascii_case(tenant)),
            None => true,
        })
        .ok_or_else(|| ProviderError::new("Teams-Tenant-Liste ohne passenden Tenant"))?;
    let field = |name: &str| {
        home[name]
            .as_str()
            .filter(|id| !id.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| ProviderError::new(format!("Teams-Tenant-Liste ohne {name}")))
    };
    Ok((
        SearchIdentity {
            user_id: field("userId")?,
            tenant_id: field("tenantId")?,
        },
        String::new(),
    ))
}

/// Search Org people via live `SubstrateSearch` on a `session::Session` and map hits to **DirectoryPerson**.
pub async fn search_org_directory_people_for_session(
    session: &session::Session,
    account_id: &AccountId,
    identity: SearchIdentity,
    query: &str,
) -> Result<Vec<DirectoryPerson>, ProviderError> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(Vec::new());
    }
    let search = SubstrateSearch::new(session, identity);
    let search_session = SearchSession::new();
    let _ = search.init(&search_session).await;
    let suggestions = search
        .suggestions(&search_session, &suggestion_text(query))
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let mut people = people_matching_typed_address(
        directory_people_from_suggestions(suggestions, account_id, query),
        query,
    );
    append_external_directory_people(&mut people, UserProfiles::new(session), account_id, query)
        .await;
    Ok(people)
}
