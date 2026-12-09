//! Org Conversation pages and list flags: which Conversations chatsvc lists on the newest page
//! and on each `backwardLink` page, and which of them are pinned, muted or hidden. New Teams
//! keeps Favorites in the CSA folder «Favorites» as well as in `properties.favorite`; both count
//! as pinned (ADR-0033 window exemption).

use super::*;

impl TeamsOrgLibraryChat {
    /// Follow one `backwardLink` inside the adapter. The Hub does not pass a page number.
    pub(super) fn follow_backward_link(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        let paging = self
            .paging
            .as_ref()
            .ok_or_else(|| ProviderError::new("keine weitere Org-Conversation-Seite"))?;
        let (page, url) = {
            let state = paging.state.lock().expect("Org-Paging");
            let url = state
                .next_url
                .clone()
                .ok_or_else(|| ProviderError::new("keine weitere Org-Conversation-Seite"))?;
            (state.pages_loaded + 1, url)
        };
        let transport = paging.transport.clone();
        let region = paging.region.clone();
        let account_id = self.account_id.clone();
        let my_user_id = self.my_user_id.clone();
        let (summaries, next_url, activity, list_flags) =
            run_on_runtime(&paging.runtime, move || async move {
                let page = ChatListing::with_transport(transport.clone(), &region)
                    .page(&url)
                    .await
                    .map_err(|err| ProviderError::new(err.to_string()))?;
                let mut summaries = summaries_from_conversations(
                    &page.conversations,
                    &account_id,
                    ContextKind::Work,
                    &my_user_id,
                );
                enrich_direct_emails(
                    transport.clone(),
                    &region,
                    &page.conversations,
                    &mut summaries,
                    &my_user_id,
                )
                .await?;
                enrich_missing_titles(transport, &region, &mut summaries, &my_user_id).await?;
                let activity: Vec<(String, i64)> =
                    last_message_epochs(&page.conversations).collect();
                let list_flags = list_flags_from_rows(&page.conversations);
                Ok((summaries, page.next_url, activity, list_flags))
            })?;
        let mut state = paging.state.lock().expect("Org-Paging");
        state.pages_loaded = page;
        state.next_url = next_url;
        state.older.extend(summaries.iter().cloned());
        state.activity.extend(activity);
        state.list_flags.extend(list_flags);
        Ok(summaries)
    }

    /// Pin, mute, and hide flags for a Hub list test when no live page is attached.
    pub fn with_list_flags(mut self, flags: Vec<(String, bool, bool, bool)>) -> Self {
        self.list_flags_override = flags
            .into_iter()
            .map(|(id, pinned, muted, hidden)| {
                (
                    id,
                    ConversationListFlags {
                        pinned,
                        muted,
                        hidden,
                    },
                )
            })
            .collect();
        self
    }

    /// Read the Teams Favorites folder now and again with every newest-page refresh.
    /// A failed first read keeps the list and counts as «not pinned»; no list error.
    pub async fn follow_favorites_folder(&mut self) {
        let Some(paging) = &self.paging else {
            return;
        };
        let favorites = read_favorites(paging.transport.clone(), &paging.region).await;
        paging.state.lock().expect("Org-Paging").favorites = Some(favorites.unwrap_or_default());
    }

    pub(super) fn list_flag(&self, conversation_id: &str) -> ConversationListFlags {
        if let Some(flags) = self.list_flags_override.get(conversation_id) {
            return *flags;
        }
        let Some(paging) = &self.paging else {
            return ConversationListFlags::default();
        };
        let state = paging.state.lock().expect("Org-Paging");
        let mut flags = state
            .list_flags
            .get(conversation_id)
            .copied()
            .unwrap_or_default();
        flags.pinned |= state
            .favorites
            .as_ref()
            .is_some_and(|favorites| favorites.contains(conversation_id));
        flags
    }

    /// Re-request Org page 1 and reset the older-page cursor. A failed fetch leaves the cache.
    pub(super) fn refresh_first_page(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        let Some(paging) = &self.paging else {
            return Ok(self.conversations.clone());
        };
        let loaded = run_on_runtime(&paging.runtime, {
            let paging = paging.clone();
            let account_id = self.account_id.clone();
            let my_user_id = self.my_user_id.clone();
            move || load_org_first_page(paging, account_id, my_user_id)
        })?;
        Ok(store_org_first_page(paging, loaded))
    }
}

/// Page 1 of the Org list, then the Favorites folder when the provider follows it.
pub(super) async fn load_org_first_page(
    paging: OrgPaging,
    account_id: AccountId,
    my_user_id: String,
) -> Result<OrgFirstPage, ProviderError> {
    let OrgPaging {
        transport, region, ..
    } = paging.clone();
    let listing = ChatListing::with_transport(transport.clone(), &region);
    let url = listing.first_page_url(50);
    let page = listing
        .page(&url)
        .await
        .map_err(|err| ProviderError::new(err.to_string()))?;
    let mut summaries = summaries_from_conversations(
        &page.conversations,
        &account_id,
        ContextKind::Work,
        &my_user_id,
    );
    enrich_direct_emails(
        transport.clone(),
        &region,
        &page.conversations,
        &mut summaries,
        &my_user_id,
    )
    .await?;
    enrich_missing_titles(transport.clone(), &region, &mut summaries, &my_user_id).await?;
    let activity: Vec<(String, i64)> = last_message_epochs(&page.conversations).collect();
    let list_flags = list_flags_from_rows(&page.conversations);
    let follows_favorites = paging.state.lock().expect("Org-Paging").favorites.is_some();
    let favorites = if follows_favorites {
        read_favorites(transport, &region).await
    } else {
        None
    };
    Ok(OrgFirstPage {
        summaries,
        next_url: page.next_url,
        activity,
        list_flags,
        favorites,
    })
}

/// A refresh whose folder read failed keeps the last folder it read.
pub(super) fn store_org_first_page(
    paging: &OrgPaging,
    loaded: OrgFirstPage,
) -> Vec<ConversationSummary> {
    let OrgFirstPage {
        summaries,
        next_url,
        activity,
        list_flags,
        favorites,
    } = loaded;
    let mut state = paging.state.lock().expect("Org-Paging");
    let vanished: Vec<String> = state
        .conversations
        .iter()
        .filter(|chat| !summaries.iter().any(|row| row.id == chat.id))
        .map(|chat| chat.id.clone())
        .collect();
    for id in vanished {
        state.list_flags.remove(&id);
    }
    state.list_flags.extend(list_flags);
    if favorites.is_some() {
        state.favorites = favorites;
    }
    state.pages_loaded = 1;
    state.next_url = next_url;
    state.conversations = summaries.clone();
    state.older.clear();
    state.activity.extend(activity);
    summaries
}

/// Favorites folder ids, or `None` when CSA did not answer with a folder.
async fn read_favorites(transport: OrgPageTransport, region: &str) -> Option<HashSet<String>> {
    let pinned = chatsvc::Pins::with_transport(AsCsa(transport), region)
        .pinned_chats()
        .await
        .ok()?;
    Some(pinned.chat_ids.into_iter().collect())
}
