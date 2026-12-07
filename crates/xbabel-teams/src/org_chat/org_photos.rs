use xbabel_store::{AvatarCache, AvatarLookup};

use crate::participant_avatar::{participant_avatar_cache_key, participant_mri};

use super::*;

/// Canonical [`AvatarCache`] key for a Teams Org Team/Group logo.
pub fn org_team_photo_cache_key(team_id: &str) -> String {
    format!("teams-org:team:{team_id}")
}

pub(super) fn row_channel_team_id(row: &Value) -> Option<String> {
    row["threadProperties"]["groupId"]
        .as_str()
        .or_else(|| row["teamSiteInformation"]["groupId"].as_str())
        .or_else(|| row["groupId"].as_str())
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
}

pub(super) fn channel_team_ids_from_conversations(rows: &[Value]) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for row in rows {
        if conversation_kind(row) != Some(ConversationKind::Channel) {
            continue;
        }
        let Some(channel_id) = row["id"].as_str().filter(|id| !id.is_empty()) else {
            continue;
        };
        if let Some(team_id) = row_channel_team_id(row) {
            map.insert(channel_id.to_owned(), team_id);
        }
    }
    map
}

/// Decoded image payload fetched from a Microsoft Graph `$value` photo endpoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrgPhotoBytes {
    pub bytes: Vec<u8>,
    pub content_type: String,
}

/// Fetch raw image bytes and content-type for one Org user's profile photo, falling back
/// from Graph 240x240 to Graph default photo and Teams Middle-Tier `profilepicturev2`
/// (which also serves federated/external and consumer-linked users).
pub async fn fetch_org_profile_photo_bytes_with_region<T: MessageTransport + Clone>(
    transport: T,
    user_id: &str,
    region: &str,
) -> Result<Option<OrgPhotoBytes>, ProviderError> {
    if !user_id.starts_with("8:") {
        let sized =
            format!("https://graph.microsoft.com/v1.0/users/{user_id}/photos/240x240/$value");
        match fetch_graph_photo_bytes(transport.clone(), sized, "Org-Profilbild").await {
            Ok(Some(photo)) => return Ok(Some(photo)),
            Ok(None) => {
                let default =
                    format!("https://graph.microsoft.com/v1.0/users/{user_id}/photo/$value");
                match fetch_graph_photo_bytes(transport.clone(), default, "Org-Profilbild").await {
                    Ok(Some(photo)) => return Ok(Some(photo)),
                    Ok(None) => {}
                    Err(err) => {
                        // Only auth/permission errors should fall through to MT; transient
                        // failures should propagate so callers back off instead of caching .missing.
                        if !err.message.contains("HTTP 401") && !err.message.contains("HTTP 403") {
                            return Err(err);
                        }
                    }
                }
            }
            Err(err) => {
                if !err.message.contains("HTTP 401") && !err.message.contains("HTTP 403") {
                    return Err(err);
                }
            }
        }
    }
    let mri = if user_id.starts_with("8:") {
        user_id.to_owned()
    } else {
        format!("8:orgid:{user_id}")
    };
    let region = if region.trim().is_empty() {
        "emea"
    } else {
        region.trim()
    };
    let mt_url = format!(
        "https://teams.cloud.microsoft/api/mt/{region}/beta/users/{mri}/profilepicturev2?size=HR96x96"
    );
    match fetch_graph_photo_bytes(transport, mt_url, "Org-MT-Profilbild").await? {
        Some(photo) if is_teams_default_silhouette(&photo.bytes) => Ok(None),
        other => Ok(other),
    }
}

/// Teams Middle-Tier `profilepicturev2` returns HTTP 200 with a fixed 2305-byte generic grey
/// silhouette JPEG when a user has no uploaded profile photo. Treat it as missing so xbabel
/// renders clean monograms instead of identical placeholder icons.
fn is_teams_default_silhouette(bytes: &[u8]) -> bool {
    const PLACEHOLDER_LEN: usize = 2305;
    const PLACEHOLDER_FNV1A_128: u128 = 0xafa7_cbfb_f411_d362_e238_2305_720a_e709;
    if bytes.len() != PLACEHOLDER_LEN {
        return false;
    }
    const OFFSET_BASIS: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
    const PRIME: u128 = 0x0000_0000_0100_0000_0000_0000_0000_013b;
    let mut hash = OFFSET_BASIS;
    for byte in bytes {
        hash ^= u128::from(*byte);
        hash = hash.wrapping_mul(PRIME);
    }
    hash == PLACEHOLDER_FNV1A_128
}

/// Merge Teams Org **Channel**s and their backing M365 `group_id` from `Pins::team_layout()`
/// into `channels` and `channel_team_ids`.
pub fn merge_channels_from_team_layout(
    channels: &mut Vec<ChannelSummary>,
    channel_team_ids: &mut HashMap<String, String>,
    account_id: &AccountId,
    teams: &[chatsvc::TeamLayout],
) {
    for team in teams {
        if team.hidden {
            continue;
        }
        let group_id = team
            .group_id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .map(str::to_owned);
        let team_name = team
            .display_name
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty());
        for channel in &team.channels {
            if channel.hidden {
                continue;
            }
            if let Some(ref gid) = group_id {
                channel_team_ids.insert(channel.channel_id.clone(), gid.clone());
            }
            let chan_name = channel
                .display_name
                .as_deref()
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .unwrap_or(if channel.general {
                    "General"
                } else {
                    "Channel"
                });
            let title = match team_name {
                Some(tname) => format!("{tname} · {chan_name}"),
                None => chan_name.to_owned(),
            };
            if let Some(existing) = channels.iter_mut().find(|c| c.id == channel.channel_id) {
                if existing.team_id.is_none() {
                    existing.team_id = group_id.clone();
                }
                if existing.title.trim().is_empty() {
                    existing.title = title;
                }
            } else {
                channels.push(ChannelSummary {
                    id: channel.channel_id.clone(),
                    account_id: account_id.clone(),
                    title,
                    unread_count: 0,
                    latest_line: String::new(),
                    team_id: group_id.clone(),
                    image: None,
                });
            }
        }
    }
}

/// Fetch raw image bytes and content-type for one Org user's 240x240 Graph profile photo.
pub async fn fetch_org_profile_photo_bytes<T: MessageTransport>(
    transport: T,
    user_id: &str,
) -> Result<Option<OrgPhotoBytes>, ProviderError> {
    let url = format!("https://graph.microsoft.com/v1.0/users/{user_id}/photos/240x240/$value");
    fetch_graph_photo_bytes(transport, url, "Org-Profilbild").await
}

/// Fetch raw image bytes and content-type for one Org Team/Group Graph photo.
pub async fn fetch_org_team_photo_bytes<T: MessageTransport>(
    transport: T,
    team_id: &str,
) -> Result<Option<OrgPhotoBytes>, ProviderError> {
    let url = format!("https://graph.microsoft.com/v1.0/groups/{team_id}/photo/$value");
    fetch_graph_photo_bytes(transport, url, "Org-Teambild").await
}

async fn fetch_graph_photo_bytes<T: MessageTransport>(
    transport: T,
    url: String,
    label: &str,
) -> Result<Option<OrgPhotoBytes>, ProviderError> {
    let answer = transport
        .send(Request::binary_get(url))
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    if answer.status == 404 {
        return Ok(None);
    }
    if !answer.is_success() {
        return Err(ProviderError::new(format!(
            "{label} HTTP {}",
            answer.status
        )));
    }
    let encoded = answer
        .body
        .get("base64")
        .or_else(|| answer.body.get("contentBase64"))
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| ProviderError::new(format!("{label} ohne Inhalt")))?;
    let bytes = decode_base64(encoded)
        .ok_or_else(|| ProviderError::new(format!("{label} ungültiges Base64")))?;
    let content_type = answer
        .body
        .get("contentType")
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("image/jpeg")
        .to_owned();
    Ok(Some(OrgPhotoBytes {
        bytes,
        content_type,
    }))
}

impl TeamsOrgLibraryChat {
    pub(super) async fn attach_live_team_layout(
        &mut self,
        session: &session::Session,
        account_id: &AccountId,
    ) {
        if let Ok(teams) = chatsvc::Pins::new(session).team_layout().await {
            merge_channels_from_team_layout(
                &mut self.channels,
                &mut self.channel_team_ids,
                account_id,
                &teams,
            );
        }
    }

    /// Fetch a Graph profile photo and keep it as this Conversation's image for seven days.
    pub fn load_profile_photo(
        &mut self,
        conversation_id: &str,
        user_id: &str,
    ) -> Result<(), ProviderError> {
        const WEEK: Duration = Duration::from_secs(7 * 24 * 60 * 60);
        if let Some((_, seen)) = self.conversation_images.get(conversation_id)
            && seen.elapsed().unwrap_or(WEEK) < WEEK
        {
            return Ok(());
        }
        let Some(paging) = &self.paging else {
            return Err(ProviderError::new(
                "Org-Profilbild braucht eine Live-Verbindung",
            ));
        };
        let transport = paging.transport.clone();
        let user_id = user_id.to_owned();
        let image = run_on_runtime(&paging.runtime, move || async move {
            fetch_org_profile_photo(transport, &user_id).await
        })?;
        self.conversation_images
            .insert(conversation_id.to_owned(), (image, SystemTime::now()));
        Ok(())
    }

    /// Fetch (or serve from [`AvatarCache`]) a Graph user profile photo and expose the local cached
    /// file path via [`ChatProvider::supplied_conversation_image`].
    ///
    /// Returns `Ok(None)` and records a 24-hour negative marker on HTTP `404`. An identity that
    /// never has an **Avatar** (a bot such as `28:…`) is `Ok(None)` with no request and no key.
    pub fn load_profile_photo_into_cache(
        &mut self,
        cache: &AvatarCache,
        conversation_id: &str,
        user_id: &str,
        now: SystemTime,
    ) -> Result<Option<String>, ProviderError> {
        let Some(mri) = participant_mri(user_id) else {
            return Ok(None);
        };
        let key = participant_avatar_cache_key(&mri);
        match cache.lookup(&key, now) {
            AvatarLookup::Hit(path) => {
                let path_str = path.to_string_lossy().into_owned();
                self.conversation_images
                    .insert(conversation_id.to_owned(), (path_str.clone(), now));
                return Ok(Some(path_str));
            }
            AvatarLookup::NegativeHit => return Ok(None),
            AvatarLookup::Miss => {}
        }
        let Some(paging) = &self.paging else {
            return Err(ProviderError::new(
                "Org-Profilbild braucht eine Live-Verbindung",
            ));
        };
        let transport = paging.transport.clone();
        let user_id = user_id.to_owned();
        let fetched = run_on_runtime(&paging.runtime, move || async move {
            fetch_org_profile_photo_bytes(transport, &user_id).await
        })?;
        let Some(photo) = fetched else {
            cache
                .mark_missing(&key, now)
                .map_err(|err| ProviderError::new(err.to_string()))?;
            return Ok(None);
        };
        let path = cache
            .store(&key, &photo.bytes, &photo.content_type, now)
            .map_err(|err| ProviderError::new(err.to_string()))?;
        let path_str = path.to_string_lossy().into_owned();
        self.conversation_images
            .insert(conversation_id.to_owned(), (path_str.clone(), now));
        Ok(Some(path_str))
    }

    /// Return the backing Team/Group id for a Channel when reported by chatsvc.
    pub fn channel_team_id(&self, channel_id: &str) -> Option<&str> {
        self.channel_team_ids.get(channel_id).map(String::as_str)
    }

    /// Fetch (or serve from [`AvatarCache`]) a Graph Team/Group logo and populate
    /// [`ChannelSummary::image`] for all Channels belonging to `team_id`.
    ///
    /// Returns `Ok(None)` and records a 24-hour negative marker on HTTP `404`.
    pub fn load_team_photo_into_cache(
        &mut self,
        cache: &AvatarCache,
        team_id: &str,
        now: SystemTime,
    ) -> Result<Option<String>, ProviderError> {
        let key = org_team_photo_cache_key(team_id);
        match cache.lookup(&key, now) {
            AvatarLookup::Hit(path) => {
                let path_str = path.to_string_lossy().into_owned();
                self.apply_team_photo_path(team_id, &path_str);
                return Ok(Some(path_str));
            }
            AvatarLookup::NegativeHit => return Ok(None),
            AvatarLookup::Miss => {}
        }
        let Some(paging) = &self.paging else {
            return Err(ProviderError::new(
                "Org-Teambild braucht eine Live-Verbindung",
            ));
        };
        let transport = paging.transport.clone();
        let team_id_owned = team_id.to_owned();
        let fetched = run_on_runtime(&paging.runtime, move || async move {
            fetch_org_team_photo_bytes(transport, &team_id_owned).await
        })?;
        let Some(photo) = fetched else {
            cache
                .mark_missing(&key, now)
                .map_err(|err| ProviderError::new(err.to_string()))?;
            return Ok(None);
        };
        let path = cache
            .store(&key, &photo.bytes, &photo.content_type, now)
            .map_err(|err| ProviderError::new(err.to_string()))?;
        let path_str = path.to_string_lossy().into_owned();
        self.apply_team_photo_path(team_id, &path_str);
        Ok(Some(path_str))
    }

    /// Build a self-contained background photo fetcher backed by this provider's live Org transport.
    pub(super) fn build_avatar_photo_fetcher(
        &self,
        kind: xbabel_core::ProviderPhotoKind,
        target_id: &str,
    ) -> Option<xbabel_core::ProviderPhotoFetcher> {
        let paging = self.paging.as_ref()?;
        let transport = paging.transport.clone();
        let runtime = paging.runtime.clone();
        let region = paging.region.clone();
        let target_id = target_id.to_owned();
        Some(Box::new(move || {
            let fetched = run_on_runtime(&runtime, move || async move {
                match kind {
                    xbabel_core::ProviderPhotoKind::User => {
                        fetch_org_profile_photo_bytes_with_region(transport, &target_id, &region)
                            .await
                    }
                    xbabel_core::ProviderPhotoKind::Team => {
                        fetch_org_team_photo_bytes(transport, &target_id).await
                    }
                }
            })
            .map_err(|err| err.message)?;
            Ok(fetched.map(|photo| (photo.bytes, photo.content_type)))
        }))
    }

    fn apply_team_photo_path(&mut self, team_id: &str, path: &str) {
        for channel in &mut self.channels {
            let matches_team = channel.team_id.as_deref() == Some(team_id)
                || self
                    .channel_team_ids
                    .get(&channel.id)
                    .is_some_and(|mapped| mapped == team_id)
                || channel.id == team_id;
            if matches_team {
                channel.image = Some(path.to_owned());
            }
        }
    }
}
