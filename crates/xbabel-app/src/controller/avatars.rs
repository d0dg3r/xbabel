use std::time::{Duration, SystemTime};
use xbabel_core::normalize_email;
use xbabel_store::{AvatarCache, AvatarLookup};
use xbabel_teams::org_chat::org_team_photo_cache_key;
use xbabel_teams::participant_avatar::{participant_avatar_cache_key, participant_mri};

use super::*;

/// Backoff duration after a transient avatar fetch error before re-queuing the same key.
const AVATAR_ERROR_RETRY_BACKOFF: Duration = Duration::from_secs(5 * 60);

/// Where a background avatar or team-logo fetch should pull image bytes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AvatarFetchSource {
    /// Microsoft Teams Org user profile photo (`users/{user_id}/photos/240x240/$value`).
    TeamsOrgUser {
        account_id: AccountId,
        user_id: String,
    },
    /// Teams Personal consumer **Participant** photo (`8:live:` MRI) through the Personal page.
    TeamsPersonalUser { account_id: AccountId, mri: String },
    /// Microsoft Teams Org Team/Group logo (`groups/{team_id}/photo/$value`).
    TeamsOrgTeam {
        account_id: AccountId,
        team_id: String,
    },
    /// Microsoft Graph user/contact photo resolved by email via an Org/Outlook token.
    GraphUserByEmail {
        account_id: AccountId,
        email: String,
    },
    /// Public or signed image URL (e.g. Google People `photos[].url`).
    RemoteUrl { url: String },
}

/// One deduplicated avatar or team-logo fetch request queued for background execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingAvatarFetch {
    pub cache_key: String,
    pub source: AvatarFetchSource,
}

/// Raw image bytes returned by a background avatar fetch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchedAvatarBytes {
    pub bytes: Vec<u8>,
    pub content_type: String,
}

#[cfg(not(test))]
pub(super) fn default_avatar_cache() -> AvatarCache {
    AvatarCache::open_default().unwrap_or_else(|_| {
        let runtime_dir = std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from);
        AvatarCache::private_fallback(runtime_dir.as_deref(), &std::env::temp_dir())
            // No private folder to be had: a cache that cannot write keeps nothing on disk.
            .unwrap_or_else(|_| AvatarCache::new(std::path::PathBuf::from("/nonexistent")))
    })
}

#[cfg(test)]
pub(super) fn default_avatar_cache() -> AvatarCache {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    AvatarCache::new(
        std::env::temp_dir().join(format!("xbabel-test-avatars-{}-{n}", std::process::id())),
    )
}

pub(crate) fn is_remote_url(value: &str) -> bool {
    value.starts_with("http://") || value.starts_with("https://")
}

pub(crate) fn url_avatar_cache_key(url: &str) -> String {
    format!("url:{url}")
}

pub(crate) fn person_email_avatar_cache_key(email: &str) -> String {
    format!("person:email:{}", normalize_email(email))
}

impl HubController {
    /// Replace the local [`AvatarCache`] backing avatar and team-logo lookups.
    #[cfg(test)]
    pub fn set_avatar_cache(&mut self, cache: AvatarCache) {
        self.avatar_cache = cache;
        self.avatar_in_flight.clear();
        self.avatar_retry_after.clear();
    }

    /// Clear cached negative (`.missing`) avatar markers and error backoff timers so an explicit
    /// user refresh retries missing contact avatars and team logos immediately.
    pub fn retry_missing_avatars(&mut self) {
        let _ = self.avatar_cache.clear_all_missing();
        self.avatar_retry_after.clear();
    }

    /// Borrow the local [`AvatarCache`].
    #[cfg(test)]
    pub fn avatar_cache(&self) -> &AvatarCache {
        &self.avatar_cache
    }

    pub(super) fn lookup_cached_avatar_path(&self, key: &str) -> Option<String> {
        match self.avatar_cache.lookup(key, SystemTime::now()) {
            AvatarLookup::Hit(path) => Some(path.to_string_lossy().into_owned()),
            AvatarLookup::NegativeHit | AvatarLookup::Miss => None,
        }
    }

    /// Cached **Avatar** of a **Participant** under its Provider-neutral MRI key (ADR-0032).
    fn lookup_participant_avatar_path(&self, participant_id: &str) -> Option<String> {
        let mri = participant_mri(participant_id)?;
        self.lookup_cached_avatar_path(&participant_avatar_cache_key(&mri))
    }

    /// Immediately resolve a local avatar path (or provider-supplied image) for a **Conversation**.
    pub(crate) fn resolve_conversation_image(&self, chat: &ConversationSummary) -> Option<String> {
        if let Some(supplied) = self
            .chat_providers
            .iter()
            .find(|provider| provider.account_id() == &chat.account_id)
            .and_then(|provider| provider.supplied_conversation_image(&chat.id))
        {
            return Some(supplied);
        }
        if let Some(path) = chat
            .direct_participant_id
            .as_deref()
            .and_then(|participant_id| self.lookup_participant_avatar_path(participant_id))
        {
            return Some(path);
        }
        if let Some(email) = chat.direct_participant_email.as_deref() {
            if let Some(person) = self.person_mail_index.resolve_by_email(email)
                && let Some(path) = self.resolve_person_avatar(person)
            {
                return Some(path);
            }
            if let Some(path) =
                self.lookup_cached_avatar_path(&person_email_avatar_cache_key(email))
            {
                return Some(path);
            }
        }
        None
    }

    /// Immediately resolve a local team/channel logo path for a **Channel**.
    pub(crate) fn resolve_channel_image(&self, channel: &ChannelSummary) -> Option<String> {
        if let Some(img) = channel.image.as_deref()
            && !img.trim().is_empty()
            && !is_remote_url(img)
        {
            return Some(img.to_owned());
        }
        if let Some(team_id) = channel
            .team_id
            .as_deref()
            .filter(|id| !id.trim().is_empty())
            && let Some(path) = self.lookup_cached_avatar_path(&org_team_photo_cache_key(team_id))
        {
            return Some(path);
        }
        if let Some(img) = channel.image.as_deref()
            && is_remote_url(img)
        {
            return self.lookup_cached_avatar_path(&url_avatar_cache_key(img));
        }
        None
    }

    /// Immediately resolve a local avatar path for a **Person**.
    pub(crate) fn resolve_person_avatar(&self, person: &xbabel_core::Person) -> Option<String> {
        if let Some(img) = person.image.as_deref()
            && !img.trim().is_empty()
        {
            if !is_remote_url(img) {
                return Some(img.to_owned());
            }
            if let Some(path) = self.lookup_cached_avatar_path(&url_avatar_cache_key(img)) {
                return Some(path);
            }
        }
        for email in &person.emails {
            if let Some(path) =
                self.lookup_cached_avatar_path(&person_email_avatar_cache_key(email))
            {
                return Some(path);
            }
        }
        for email in &person.emails {
            let norm = normalize_email(email);
            if let Some(chat) = self.cached_conversations.iter().find(|c| {
                c.direct_participant_email
                    .as_deref()
                    .is_some_and(|e| normalize_email(e) == norm)
            }) && let Some(pid) = chat.direct_participant_id.as_deref()
                && let Some(path) = self.lookup_participant_avatar_path(pid)
            {
                return Some(path);
            }
        }
        None
    }

    /// Immediately resolve the header image for an open **Conversation** or **Channel**.
    pub(crate) fn resolve_open_stream_header_image(&self, id: &str) -> Option<String> {
        if let Some(chat) = self.conversation_for(id) {
            return self.resolve_conversation_image(chat);
        }
        if let Some(channel) = self.cached_channels.iter().find(|c| c.id == id) {
            return self.resolve_channel_image(channel);
        }
        None
    }

    /// Immediately resolve an individual sender's local avatar path for a [`ChatLine`].
    ///
    /// Used in Group and Channel streams so individual message authors never inherit the
    /// Channel or Group logo. Returns `None` (monogram) when the sender has no cached avatar.
    pub(crate) fn resolve_chat_line_sender_image(&self, line: &ChatLine) -> Option<String> {
        if let Some(sender_id) = line.sender_id.as_deref().filter(|id| !id.trim().is_empty())
            && let Some(path) = self.resolve_participant_avatar(sender_id, None)
        {
            return Some(path);
        }
        if let Some(sender_name) = line
            .sender_name
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            && let Some(person) = self
                .person_mail_index
                .people()
                .iter()
                .find(|p| p.display_name.eq_ignore_ascii_case(sender_name))
            && let Some(path) = self.resolve_person_avatar(person)
        {
            return Some(path);
        }
        None
    }

    /// Build a live provider-session photo fetcher for `req`, when a connected [`ChatProvider`]
    /// for that account can fetch the photo without a separate Outlook Graph token.
    pub fn provider_avatar_fetcher(
        &self,
        req: &PendingAvatarFetch,
    ) -> Option<xbabel_core::ProviderPhotoFetcher> {
        let (account_id, kind, target_id) = match &req.source {
            AvatarFetchSource::TeamsOrgUser {
                account_id,
                user_id,
            } => (
                account_id,
                xbabel_core::ProviderPhotoKind::User,
                user_id.as_str(),
            ),
            AvatarFetchSource::TeamsOrgTeam {
                account_id,
                team_id,
            } => (
                account_id,
                xbabel_core::ProviderPhotoKind::Team,
                team_id.as_str(),
            ),
            AvatarFetchSource::TeamsPersonalUser { account_id, mri } => (
                account_id,
                xbabel_core::ProviderPhotoKind::User,
                mri.as_str(),
            ),
            AvatarFetchSource::GraphUserByEmail { .. } | AvatarFetchSource::RemoteUrl { .. } => {
                return None;
            }
        };
        self.chat_providers
            .iter()
            .find(|provider| provider.account_id() == account_id)
            .and_then(|provider| provider.avatar_photo_fetcher(kind, target_id))
    }

    /// Immediately resolve a local avatar path for a call **Participant** (tile or chip).
    pub(crate) fn resolve_participant_avatar(
        &self,
        participant_id: &str,
        email: Option<&str>,
    ) -> Option<String> {
        let normalized = Self::presence_participant_key(participant_id);
        if let Some(path) = self.lookup_participant_avatar_path(participant_id) {
            return Some(path);
        }
        if let Some(email) = email {
            if let Some(person) = self.person_mail_index.resolve_by_email(email)
                && let Some(path) = self.resolve_person_avatar(person)
            {
                return Some(path);
            }
            if let Some(path) =
                self.lookup_cached_avatar_path(&person_email_avatar_cache_key(email))
            {
                return Some(path);
            }
        }
        if let Some(chat) = self.cached_conversations.iter().find(|c| {
            c.direct_participant_id
                .as_deref()
                .is_some_and(|pid| Self::presence_participant_key(pid) == normalized)
        }) {
            return self.resolve_conversation_image(chat);
        }
        None
    }

    pub(super) fn cockpit_participant_chips(
        &self,
        active: Option<&xbabel_core::Participant>,
    ) -> Vec<CockpitParticipantChip> {
        let participants = self.active_call_participants();
        if participants.len() <= 1 {
            return Vec::new();
        }
        let active_id = active.map(|p| p.id.as_str());
        participants
            .into_iter()
            .map(|p| {
                let selected = Some(p.id.as_str()) == active_id;
                let image = self.resolve_participant_avatar(&p.id, p.email.as_deref());
                CockpitParticipantChip {
                    id: p.id,
                    display_name: p.display_name,
                    email: p.email,
                    image,
                    selected,
                }
            })
            .collect()
    }

    /// Drain deduplicated missing avatar/logo fetches across Chats, Channels, open-stream senders,
    /// People, Today, and Call Cockpit.
    ///
    /// Skips fresh [`AvatarLookup::Hit`], active 24h [`AvatarLookup::NegativeHit`], and keys already in flight.
    pub fn take_pending_avatar_fetches(&mut self, now: SystemTime) -> Vec<PendingAvatarFetch> {
        let mut candidates: Vec<PendingAvatarFetch> = Vec::new();
        let graph_account_id = self.first_graph_avatar_account();

        for chat in &self.cached_conversations {
            if chat.kind == ConversationKind::Direct
                && matches!(
                    self.provider_of_account(&chat.account_id),
                    ProviderKind::TeamsOrg | ProviderKind::TeamsPersonal
                )
                && let Some(pid) = chat.direct_participant_id.as_deref()
                && let Some(req) = self.participant_avatar_request(&chat.account_id, pid)
            {
                candidates.push(req);
            }
        }

        if let Some(open) = &self.open_thread
            && let Some(stream_account) = self.open_stream_account(&open.conversation_id)
            && matches!(
                self.provider_of_account(stream_account),
                ProviderKind::TeamsOrg | ProviderKind::TeamsPersonal
            )
        {
            let senders = open
                .lines
                .iter()
                .filter(|line| !line.from_self)
                .filter_map(|line| line.sender_id.as_deref());
            for sender_id in senders {
                if let Some(req) = self.participant_avatar_request(stream_account, sender_id) {
                    candidates.push(req);
                }
            }
        }

        for channel in &self.cached_channels {
            if self.provider_of_account(&channel.account_id) == ProviderKind::TeamsOrg
                && self.avatar_supplier_connected(&channel.account_id)
                && let Some(team_id) = channel
                    .team_id
                    .as_deref()
                    .map(str::trim)
                    .filter(|id| !id.is_empty())
            {
                candidates.push(PendingAvatarFetch {
                    cache_key: org_team_photo_cache_key(team_id),
                    source: AvatarFetchSource::TeamsOrgTeam {
                        account_id: channel.account_id.clone(),
                        team_id: team_id.to_owned(),
                    },
                });
            }
        }

        for person in self.person_mail_index.people() {
            if let Some(img) = person.image.as_deref() {
                if is_remote_url(img) {
                    candidates.push(PendingAvatarFetch {
                        cache_key: url_avatar_cache_key(img),
                        source: AvatarFetchSource::RemoteUrl {
                            url: img.to_owned(),
                        },
                    });
                }
                continue;
            }
            if let Some(account_id) = &graph_account_id
                && let Some(email) = person.emails.first()
                && !email.trim().is_empty()
            {
                candidates.push(PendingAvatarFetch {
                    cache_key: person_email_avatar_cache_key(email),
                    source: AvatarFetchSource::GraphUserByEmail {
                        account_id: account_id.clone(),
                        email: normalize_email(email),
                    },
                });
            }
        }

        if let Some(call_account) = self.active_call_account()
            && matches!(
                self.provider_of_account(call_account),
                ProviderKind::TeamsOrg | ProviderKind::TeamsPersonal
            )
        {
            for participant in self.active_call_participants() {
                if let Some(req) = self.participant_avatar_request(call_account, &participant.id) {
                    candidates.push(req);
                }
            }
        }

        let mut queued = Vec::new();
        for req in candidates {
            if self.avatar_in_flight.contains(&req.cache_key) {
                continue;
            }
            if self
                .avatar_retry_after
                .get(&req.cache_key)
                .is_some_and(|retry_after| now < *retry_after)
            {
                continue;
            }
            match self.avatar_cache.lookup(&req.cache_key, now) {
                AvatarLookup::Hit(_) | AvatarLookup::NegativeHit => continue,
                AvatarLookup::Miss => {
                    self.avatar_in_flight.insert(req.cache_key.clone());
                    queued.push(req);
                }
            }
        }
        queued
    }

    /// **Account** of the open **Conversation** or **Channel** whose senders are on screen.
    fn open_stream_account(&self, id: &str) -> Option<&AccountId> {
        if let Some(chat) = self.conversation_for(id) {
            return Some(&chat.account_id);
        }
        self.cached_channels
            .iter()
            .find(|channel| channel.id == id)
            .map(|channel| &channel.account_id)
    }

    /// Fetch request for a **Participant**'s **Avatar**, queued against the **Account** that
    /// serves its MRI kind (ADR-0032). `None` when no such **Account** is connected or the MRI
    /// kind never has an **Avatar**: no fetch and no negative marker.
    fn participant_avatar_request(
        &self,
        conversation_account: &AccountId,
        participant_id: &str,
    ) -> Option<PendingAvatarFetch> {
        let mri = participant_mri(participant_id)?;
        let source = if mri.starts_with("8:live:") {
            AvatarFetchSource::TeamsPersonalUser {
                account_id: self.personal_avatar_supplier(conversation_account)?,
                mri: mri.clone(),
            }
        } else {
            AvatarFetchSource::TeamsOrgUser {
                account_id: self.org_avatar_supplier(conversation_account)?,
                user_id: mri.strip_prefix("8:orgid:")?.to_owned(),
            }
        };
        Some(PendingAvatarFetch {
            cache_key: participant_avatar_cache_key(&mri),
            source,
        })
    }

    /// The **Conversation**'s own Teams Personal **Account**; for an Org **Conversation** the
    /// first connected Teams Personal **Account** (a consumer **Participant** in Org).
    fn personal_avatar_supplier(&self, conversation_account: &AccountId) -> Option<AccountId> {
        self.connected_avatar_supplier(conversation_account, ProviderKind::TeamsPersonal)
    }

    /// The **Conversation**'s own Teams Org **Account**; for a Personal **Conversation** the
    /// first connected Teams Org **Account**.
    fn org_avatar_supplier(&self, conversation_account: &AccountId) -> Option<AccountId> {
        self.connected_avatar_supplier(conversation_account, ProviderKind::TeamsOrg)
    }

    /// A `kind` `conversation_account` serves its own **Participants**, and only while connected:
    /// another tenant of the same kind would answer the silhouette and leave a 24h marker.
    /// Only a **Conversation** of the other kind falls back to the first connected `kind`
    /// **Account**. `None` leaves the **Participant** unqueued and unmarked.
    fn connected_avatar_supplier(
        &self,
        conversation_account: &AccountId,
        kind: ProviderKind,
    ) -> Option<AccountId> {
        if self.provider_of_account(conversation_account) == kind {
            return self
                .avatar_supplier_connected(conversation_account)
                .then(|| conversation_account.clone());
        }
        self.chat_providers
            .iter()
            .find(|provider| {
                self.provider_of_account(provider.account_id()) == kind
                    && provider.session_health() == SessionHealth::Connected
            })
            .map(|provider| provider.account_id().clone())
    }

    fn avatar_supplier_connected(&self, account_id: &AccountId) -> bool {
        self.chat_providers.iter().any(|provider| {
            provider.account_id() == account_id
                && provider.session_health() == SessionHealth::Connected
        })
    }

    fn first_graph_avatar_account(&self) -> Option<AccountId> {
        self.config
            .accounts
            .iter()
            .find(|acc| acc.provider == ProviderKind::TeamsOrg)
            .map(|acc| acc.id.clone())
    }

    /// Persist a completed background avatar fetch into [`AvatarCache`] and clear its in-flight mark.
    ///
    /// Returns `true` when a new image was stored and the UI should refresh.
    pub fn apply_avatar_fetch_result(
        &mut self,
        req: &PendingAvatarFetch,
        result: Result<Option<FetchedAvatarBytes>, String>,
        now: SystemTime,
    ) -> bool {
        self.avatar_in_flight.remove(&req.cache_key);
        match result {
            Ok(Some(photo)) => {
                self.avatar_retry_after.remove(&req.cache_key);
                let Ok(path) =
                    self.avatar_cache
                        .store(&req.cache_key, &photo.bytes, &photo.content_type, now)
                else {
                    return false;
                };
                let path_str = path.to_string_lossy().into_owned();
                if let AvatarFetchSource::TeamsOrgTeam {
                    account_id,
                    team_id,
                } = &req.source
                {
                    for channel in &mut self.cached_channels {
                        if &channel.account_id == account_id
                            && channel.team_id.as_deref() == Some(team_id.as_str())
                        {
                            channel.image = Some(path_str.clone());
                        }
                    }
                }
                true
            }
            Ok(None) => {
                self.avatar_retry_after.remove(&req.cache_key);
                let _ = self.avatar_cache.mark_missing(&req.cache_key, now);
                false
            }
            Err(_) => {
                self.avatar_retry_after
                    .insert(req.cache_key.clone(), now + AVATAR_ERROR_RETRY_BACKOFF);
                false
            }
        }
    }
}
