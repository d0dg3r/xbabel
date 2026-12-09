//! View data for the **Drafts** list header and its calm empty state.

use super::*;

/// The **Drafts** list header: localized title and how many **DraftProposal**s the active **Context** lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftsListHeader {
    pub title: &'static str,
    pub count: usize,
}

impl HubController {
    /// Title and **DraftProposal** count of the active **Context** for the **Drafts** list header.
    pub fn drafts_list_header(&self) -> DraftsListHeader {
        DraftsListHeader {
            title: match self.interface_language {
                InterfaceLanguage::German => "Entwürfe",
                InterfaceLanguage::English => "Drafts",
            },
            count: self
                .list_drafts_for_active_context()
                .map(|drafts| drafts.len())
                .unwrap_or(0),
        }
    }

    /// Calm sentence for an empty **Drafts** list; `None` while the active **Context** lists a **DraftProposal**.
    pub fn drafts_list_placeholder(&self) -> Option<&'static str> {
        if self.drafts_list_header().count > 0 {
            return None;
        }
        Some(match self.interface_language {
            InterfaceLanguage::German => "Keine Entwürfe in diesem Kontext.",
            InterfaceLanguage::English => "No drafts in this Context.",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_core::{AccountId, ContextFilter, DraftProposal, DraftProposalKind};
    use xbabel_store::{DraftStore, SqliteHubStore};

    fn draft(id: &str, context_id: ContextKind) -> DraftProposal {
        DraftProposal {
            id: id.into(),
            kind: DraftProposalKind::ChatReply,
            context_id,
            account_id: AccountId("acc-1".into()),
            conversation_id: Some("conv-1".into()),
            body: "Hallo".into(),
            event_id: None,
            title: None,
            start_epoch_secs: None,
            end_epoch_secs: None,
            description: None,
            location: None,
        }
    }

    fn hub_with_drafts(drafts: &[DraftProposal]) -> HubController {
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        for draft in drafts {
            store.create_draft(draft).expect("seed draft");
        }
        HubController::boot(HubConfig::default(), Box::new(store)).expect("boot")
    }

    #[test]
    fn drafts_header_counts_draft_proposals_of_the_active_context_in_the_interface_language() {
        let mut hub = hub_with_drafts(&[
            draft("w1", ContextKind::Work),
            draft("w2", ContextKind::Work),
            draft("p1", ContextKind::Personal),
        ]);
        hub.set_context_filter(ContextFilter::Work);
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.drafts_list_header(),
            DraftsListHeader {
                title: "Entwürfe",
                count: 2
            }
        );
        hub.resolve_interface_language("en");
        assert_eq!(hub.drafts_list_header().title, "Drafts");
    }

    #[test]
    fn drafts_placeholder_is_a_localized_sentence_only_while_the_context_has_no_draft_proposal() {
        let mut hub = hub_with_drafts(&[draft("p1", ContextKind::Personal)]);
        hub.set_context_filter(ContextFilter::Work);
        hub.resolve_interface_language("de");
        assert_eq!(
            hub.drafts_list_placeholder(),
            Some("Keine Entwürfe in diesem Kontext.")
        );
        hub.resolve_interface_language("en");
        assert_eq!(
            hub.drafts_list_placeholder(),
            Some("No drafts in this Context.")
        );
        hub.set_context_filter(ContextFilter::Personal);
        assert_eq!(hub.drafts_list_placeholder(), None);
    }
}
