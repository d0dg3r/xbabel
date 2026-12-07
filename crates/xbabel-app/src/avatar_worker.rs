//! Non-blocking background avatar and team-logo fetch worker for the GPUI shell.

use std::time::SystemTime;

use gpui_kit::Context;
use xbabel_mail::{GraphPhotoTarget, fetch_graph_person_photo_bytes, fetch_remote_photo_bytes};

use crate::controller::{AvatarFetchSource, FetchedAvatarBytes, PendingAvatarFetch};
use crate::{ChatMediaItem, XbabelHubView, detect_image_format};
use gpui_kit::Image;

const GRAPH_V1_ROOT: &str = "https://graph.microsoft.com/v1.0";
const MAX_BATCH_PER_TICK: usize = 8;

struct PreparedAvatarJob {
    request: PendingAvatarFetch,
    token: Option<String>,
}

impl XbabelHubView {
    pub(crate) fn apply_background_chat_media(&mut self) -> bool {
        let fetched = self.hub.take_loaded_chat_media();
        if fetched.is_empty() {
            return false;
        }
        let mut changed = false;
        for (url, result) in fetched {
            let item = match result {
                Ok(bytes) => match detect_image_format(&bytes) {
                    Some(format) => {
                        ChatMediaItem::Ready(std::sync::Arc::new(Image::from_bytes(format, bytes)))
                    }
                    None => ChatMediaItem::Failed,
                },
                Err(_) => ChatMediaItem::Failed,
            };
            self.chat_media.insert(url, item);
            changed = true;
        }
        changed
    }

    /// Drain deduplicated missing avatar/logo fetches and execute them off the UI event loop.
    pub(crate) fn poll_background_avatars(&mut self, cx: &mut Context<Self>) {
        let now = SystemTime::now();
        let pending = self.hub.take_pending_avatar_fetches(now);
        if pending.is_empty() {
            return;
        }
        let mut jobs = Vec::with_capacity(pending.len());
        for request in pending {
            let token = match &request.source {
                AvatarFetchSource::TeamsOrgUser { account_id, .. }
                | AvatarFetchSource::TeamsOrgTeam { account_id, .. }
                | AvatarFetchSource::GraphUserByEmail { account_id, .. } => self
                    .hub
                    .secrets()
                    .get_secret(&xbabel_core::outlook_graph_secret_key(account_id))
                    .ok()
                    .flatten(),
                AvatarFetchSource::RemoteUrl { .. } => None,
            };
            jobs.push(PreparedAvatarJob { request, token });
        }

        for chunk in jobs.chunks(MAX_BATCH_PER_TICK) {
            let batch: Vec<(PendingAvatarFetch, Option<String>)> = chunk
                .iter()
                .map(|job| (job.request.clone(), job.token.clone()))
                .collect();
            cx.spawn(async move |this, cx| {
                let outcomes = cx
                    .background_executor()
                    .spawn(async move {
                        let mut results = Vec::with_capacity(batch.len());
                        for (request, token) in batch {
                            let outcome = execute_avatar_fetch(&request, token.as_deref());
                            results.push((request, outcome));
                        }
                        results
                    })
                    .await;

                let _ = this.update(cx, |view, cx| {
                    let completed_at = SystemTime::now();
                    let mut changed = false;
                    for (request, outcome) in outcomes {
                        if view
                            .hub
                            .apply_avatar_fetch_result(&request, outcome, completed_at)
                        {
                            changed = true;
                        }
                    }
                    if changed && view.hub.hub_window_visible() {
                        cx.notify();
                    }
                });
            })
            .detach();
        }
    }
}

fn execute_avatar_fetch(
    req: &PendingAvatarFetch,
    token: Option<&str>,
) -> Result<Option<FetchedAvatarBytes>, String> {
    let fetched = match &req.source {
        AvatarFetchSource::TeamsOrgUser { user_id, .. } => {
            let Some(token) = token else {
                return Err("missing Teams Org Graph token".into());
            };
            fetch_graph_person_photo_bytes(GRAPH_V1_ROOT, token, GraphPhotoTarget::User(user_id))?
        }
        AvatarFetchSource::TeamsOrgTeam { team_id, .. } => {
            let Some(token) = token else {
                return Err("missing Teams Org Graph token".into());
            };
            fetch_graph_person_photo_bytes(GRAPH_V1_ROOT, token, GraphPhotoTarget::Group(team_id))?
        }
        AvatarFetchSource::GraphUserByEmail { email, .. } => {
            let Some(token) = token else {
                return Err("missing Microsoft Graph token".into());
            };
            fetch_graph_person_photo_bytes(GRAPH_V1_ROOT, token, GraphPhotoTarget::User(email))?
        }
        AvatarFetchSource::RemoteUrl { url } => fetch_remote_photo_bytes(url)?,
    };
    Ok(fetched.map(|photo| FetchedAvatarBytes {
        bytes: photo.bytes,
        content_type: photo.content_type,
    }))
}
