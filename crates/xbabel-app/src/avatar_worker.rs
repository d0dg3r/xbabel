//! Non-blocking background avatar and team-logo fetch worker for the GPUI shell.

use std::time::SystemTime;

use gpui_kit::Context;
use xbabel_core::ProviderPhotoFetcher;
use xbabel_mail::{GraphPhotoTarget, fetch_graph_person_photo_bytes, fetch_remote_photo_bytes};

use crate::XbabelHubView;
use crate::controller::{AvatarFetchSource, FetchedAvatarBytes, PendingAvatarFetch};

const GRAPH_V1_ROOT: &str = "https://graph.microsoft.com/v1.0";
const MAX_BATCH_PER_TICK: usize = 8;

struct PreparedAvatarJob {
    request: PendingAvatarFetch,
    provider_fetcher: Option<ProviderPhotoFetcher>,
    token: Option<String>,
}

impl XbabelHubView {
    /// Drain deduplicated missing avatar/logo fetches and execute them off the UI event loop.
    pub(crate) fn poll_background_avatars(&mut self, cx: &mut Context<Self>) {
        let now = SystemTime::now();
        let pending = self.hub.take_pending_avatar_fetches(now);
        if pending.is_empty() {
            return;
        }
        let mut jobs = Vec::with_capacity(pending.len());
        for request in pending {
            let provider_fetcher = self.hub.provider_avatar_fetcher(&request);
            let token = if provider_fetcher.is_some() {
                None
            } else {
                match &request.source {
                    AvatarFetchSource::TeamsOrgUser { account_id, .. }
                    | AvatarFetchSource::TeamsOrgTeam { account_id, .. }
                    | AvatarFetchSource::GraphUserByEmail { account_id, .. } => self
                        .hub
                        .secrets()
                        .get_secret(&xbabel_core::outlook_graph_secret_key(account_id))
                        .ok()
                        .flatten(),
                    AvatarFetchSource::TeamsPersonalUser { .. }
                    | AvatarFetchSource::RemoteUrl { .. } => None,
                }
            };
            jobs.push(PreparedAvatarJob {
                request,
                provider_fetcher,
                token,
            });
        }

        let mut iter = jobs.into_iter();
        loop {
            let batch: Vec<PreparedAvatarJob> = iter.by_ref().take(MAX_BATCH_PER_TICK).collect();
            if batch.is_empty() {
                break;
            }
            cx.spawn(async move |this, cx| {
                let outcomes = cx
                    .background_executor()
                    .spawn(async move {
                        let mut results = Vec::with_capacity(batch.len());
                        for job in batch {
                            let outcome = execute_avatar_fetch(
                                &job.request,
                                job.provider_fetcher,
                                job.token.as_deref(),
                            );
                            results.push((job.request, outcome));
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
    provider_fetcher: Option<ProviderPhotoFetcher>,
    token: Option<&str>,
) -> Result<Option<FetchedAvatarBytes>, String> {
    if let Some(fetcher) = provider_fetcher {
        let fetched = fetcher()?;
        return Ok(fetched.map(|(bytes, content_type)| FetchedAvatarBytes {
            bytes,
            content_type,
        }));
    }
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
        AvatarFetchSource::TeamsPersonalUser { .. } => {
            return Err("Teams Personal page is not live".into());
        }
        AvatarFetchSource::RemoteUrl { url } => fetch_remote_photo_bytes(url)?,
    };
    Ok(fetched.map(|photo| FetchedAvatarBytes {
        bytes: photo.bytes,
        content_type: photo.content_type,
    }))
}
