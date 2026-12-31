//! Org Conversation pages and list flags: which Conversations chatsvc lists on the newest page
//! and on each `backwardLink` page, and which of them are pinned, muted or hidden. New Teams
//! keeps Favorites in the CSA folder «Favorites» as well as in `properties.favorite`; both count
//! as pinned (ADR-0033 window exemption).

use super::*;
use xbabel_core::{ArchiveWalk, ArchiveWalkReach};

impl TeamsOrgLibraryChat {
    /// Re-request page 1 off the caller; the tick takes it (`take_inbox_refresh`).
    pub(super) fn begin_inbox_refresh(&self) -> bool {
        let Some(paging) = &self.paging else {
            return false;
        };
        if self.background_inbox.running.swap(true, Ordering::AcqRel) {
            return true;
        }
        let account_id = self.account_id.clone();
        let my_user_id = self.my_user_id.clone();
        let paging = paging.clone();
        let background = Arc::clone(&self.background_inbox);
        let runtime = paging.runtime.clone();
        std::thread::spawn(move || {
            let loaded =
                runtime.block_on(load_org_first_page(paging.clone(), account_id, my_user_id));
            let stored = loaded.map(|page| store_org_first_page(&paging, page));
            *background.result.lock().expect("Org-Inbox") = Some(stored.map_err(|err| err.message));
            background.running.store(false, Ordering::Release);
        });
        true
    }

    pub(super) fn inbox_refresh_pending(&self) -> bool {
        self.background_inbox.running.load(Ordering::Acquire)
            || self
                .background_inbox
                .result
                .lock()
                .expect("Org-Inbox")
                .is_some()
    }

    pub(super) fn take_inbox_refresh(
        &self,
    ) -> Option<Result<Vec<ConversationSummary>, ProviderError>> {
        self.background_inbox
            .result
            .lock()
            .expect("Org-Inbox")
            .take()
            .map(|result| result.map_err(ProviderError::new))
    }

    /// Follow one `backwardLink` inside the adapter. The Hub does not pass a page number.
    pub(super) fn follow_backward_link(&self) -> Result<Vec<ConversationSummary>, ProviderError> {
        let paging = self
            .paging
            .as_ref()
            .ok_or_else(|| ProviderError::new("keine weitere Org-Conversation-Seite"))?;
        let url = paging
            .state
            .lock()
            .expect("Org-Paging")
            .next_url
            .clone()
            .ok_or_else(|| ProviderError::new("keine weitere Org-Conversation-Seite"))?;
        let loaded = run_on_runtime(&paging.runtime, {
            let paging = paging.clone();
            let account_id = self.account_id.clone();
            let my_user_id = self.my_user_id.clone();
            move || load_org_older_page(paging, url, account_id, my_user_id)
        })?;
        Ok(store_org_older_page(paging, loaded))
    }

    /// Walk older `backwardLink` pages off the caller, as far as `reach` says (ADR-0033).
    pub(super) fn begin_archive_walk(&self, reach: ArchiveWalkReach) -> bool {
        let Some(paging) = &self.paging else {
            return false;
        };
        if paging.archive_walk.running.swap(true, Ordering::AcqRel) {
            return true;
        }
        let account_id = self.account_id.clone();
        let my_user_id = self.my_user_id.clone();
        let paging = paging.clone();
        std::thread::spawn(move || {
            let walked = paging.runtime.block_on(walk_org_archive(
                paging.clone(),
                account_id,
                my_user_id,
                reach,
            ));
            *paging.archive_walk.result.lock().expect("Org-Archiv") = Some(walked);
            paging.archive_walk.running.store(false, Ordering::Release);
        });
        true
    }

    pub(super) fn archive_walk_pending(&self) -> bool {
        self.paging.as_ref().is_some_and(|paging| {
            paging.archive_walk.running.load(Ordering::Acquire)
                || paging
                    .archive_walk
                    .result
                    .lock()
                    .expect("Org-Archiv")
                    .is_some()
        })
    }

    pub(super) fn take_archive_walk(&self) -> Option<ArchiveWalk> {
        let paging = self.paging.as_ref()?;
        paging
            .archive_walk
            .result
            .lock()
            .expect("Org-Archiv")
            .take()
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
                        request: false,
                    },
                )
            })
            .collect();
        self
    }

    /// Mark a **Conversation** as one somebody new started, for a Hub test.
    pub fn with_chat_request(mut self, conversation_id: impl Into<String>) -> Self {
        let flags = self.list_flags_override.entry(conversation_id.into());
        flags.or_default().request = true;
        self
    }

    /// How Teams wants a request answered. `None`: nobody to block, or nobody known.
    pub(super) fn chat_request_answer(
        &self,
        conversation_id: &str,
        accept: bool,
    ) -> Option<ChatRequestAnswer> {
        let chat = self.listed_conversation(conversation_id)?;
        if chat.kind != ConversationKind::Direct {
            return accept.then(|| ChatRequestAnswer::AcceptGroup {
                conversation_id: conversation_id.to_owned(),
                own_user_id: self.my_user_id.clone(),
            });
        }
        let person_id = chat.direct_participant_id?;
        Some(if accept {
            ChatRequestAnswer::AcceptPerson { person_id }
        } else {
            ChatRequestAnswer::Block { person_id }
        })
    }

    fn listed_conversation(&self, conversation_id: &str) -> Option<ConversationSummary> {
        let is_it = |chat: &&ConversationSummary| chat.id == conversation_id;
        let paged = self.paging.as_ref().and_then(|paging| {
            let state = paging.state.lock().expect("Org-Paging");
            let mut chats = state.conversations.iter().chain(&state.older);
            chats.find(is_it).cloned()
        });
        paged.or_else(|| self.conversations.iter().find(is_it).cloned())
    }

    /// The request is accepted; the next listing says so too.
    pub(super) fn note_accepted_request(&mut self, conversation_id: &str) {
        if let Some(flags) = self.list_flags_override.get_mut(conversation_id) {
            flags.request = false;
        }
        if let Some(paging) = &self.paging
            && let Some(flags) = (paging.state.lock().expect("Org-Paging"))
                .list_flags
                .get_mut(conversation_id)
        {
            flags.request = false;
        }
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

    /// Read the Teams activity feed now and again with every newest-page refresh.
    pub async fn follow_activity_feed(&mut self) {
        let Some(paging) = &self.paging else {
            return;
        };
        let mentioned = read_mentioned(paging.transport.clone(), &paging.region).await;
        paging.state.lock().expect("Org-Paging").mentioned = Some(mentioned);
    }

    pub(super) fn rows_the_feed_names(&self) -> Vec<String> {
        self.paging
            .as_ref()
            .and_then(|paging| paging.state.lock().expect("Org-Paging").mentioned.clone())
            .unwrap_or_default()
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

/// Page 1 of the Org list, then the Favorites folder and the activity feed when the provider
/// follows them.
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
    let (follows_favorites, follows_feed) = {
        let state = paging.state.lock().expect("Org-Paging");
        (state.favorites.is_some(), state.mentioned.is_some())
    };
    let favorites = if follows_favorites {
        read_favorites(transport.clone(), &region).await
    } else {
        None
    };
    let mentioned = if follows_feed {
        Some(read_mentioned(transport, &region).await)
    } else {
        None
    };
    Ok(OrgFirstPage {
        summaries,
        next_url: page.next_url,
        activity,
        list_flags,
        favorites,
        mentioned,
    })
}

/// One older Org page before it is stored on the cursor.
pub(super) struct OrgOlderPage {
    summaries: Vec<ConversationSummary>,
    next_url: Option<String>,
    activity: Vec<(String, i64)>,
    list_flags: HashMap<String, ConversationListFlags>,
}

/// The `backwardLink` page at `url`, with Direct emails and missing titles filled in.
async fn load_org_older_page(
    paging: OrgPaging,
    url: String,
    account_id: AccountId,
    my_user_id: String,
) -> Result<OrgOlderPage, ProviderError> {
    let OrgPaging {
        transport, region, ..
    } = paging;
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
    Ok(OrgOlderPage {
        summaries,
        next_url: page.next_url,
        activity: last_message_epochs(&page.conversations).collect(),
        list_flags: list_flags_from_rows(&page.conversations),
    })
}

/// Move the cursor past an older page and keep its rows, activity and list flags.
fn store_org_older_page(paging: &OrgPaging, loaded: OrgOlderPage) -> Vec<ConversationSummary> {
    let mut state = paging.state.lock().expect("Org-Paging");
    state.pages_loaded += 1;
    state.next_url = loaded.next_url;
    state.older.extend(loaded.summaries.iter().cloned());
    state.activity.extend(loaded.activity);
    state.list_flags.extend(loaded.list_flags);
    loaded.summaries
}

/// Every older page up to the oldest, or the next one only. A failed page ends the walk and
/// keeps the rows of the pages walked before it; the cursor stays on the failed page.
async fn walk_org_archive(
    paging: OrgPaging,
    account_id: AccountId,
    my_user_id: String,
    reach: ArchiveWalkReach,
) -> ArchiveWalk {
    let mut walk = ArchiveWalk::default();
    loop {
        let next_url = paging.state.lock().expect("Org-Paging").next_url.clone();
        let Some(url) = next_url else {
            return walk;
        };
        match load_org_older_page(paging.clone(), url, account_id.clone(), my_user_id.clone()).await
        {
            Ok(page) => walk.rows.extend(store_org_older_page(&paging, page)),
            Err(err) => {
                walk.failed = Some(err);
                return walk;
            }
        }
        if reach == ArchiveWalkReach::NextPage {
            return walk;
        }
    }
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
        mentioned,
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
    if mentioned.is_some() {
        state.mentioned = mentioned;
    }
    state.pages_loaded = 1;
    state.next_url = next_url;
    state.conversations = summaries.clone();
    state.older.clear();
    state.activity.extend(activity);
    summaries
}

async fn read_mentioned(transport: OrgPageTransport, region: &str) -> Vec<String> {
    crate::activity_mentions::mentioned_rows(chatsvc::ActivityFeed::with_transport(
        transport, region,
    ))
    .await
}

/// Favorites folder ids, or `None` when CSA did not answer with a folder.
async fn read_favorites(transport: OrgPageTransport, region: &str) -> Option<HashSet<String>> {
    let pinned = chatsvc::Pins::with_transport(AsCsa(transport), region)
        .pinned_chats()
        .await
        .ok()?;
    Some(pinned.chat_ids.into_iter().collect())
}
