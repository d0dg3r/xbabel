//! Babelfish «Entwürfe» rail: list / preview / discard / accept-prefill via `DraftStore`.

use super::*;
use xbabel_core::{DraftProposal, DraftProposalKind};

impl HubController {
    /// Drafts visible under the active **Context** filter (Work / Personal / All).
    pub fn list_drafts_for_active_context(&self) -> Result<Vec<DraftProposal>, StoreError> {
        match self.context_filter {
            ContextFilter::All => {
                let mut drafts = self.store.list_drafts_by_context(ContextKind::Work)?;
                drafts.extend(self.store.list_drafts_by_context(ContextKind::Personal)?);
                Ok(drafts)
            }
            ContextFilter::Work => self.store.list_drafts_by_context(ContextKind::Work),
            ContextFilter::Personal => self.store.list_drafts_by_context(ContextKind::Personal),
        }
    }

    /// Badge count for the «Entwürfe» rail (= drafts for the active **Context**).
    pub fn drafts_badge_count(&self) -> Result<usize, StoreError> {
        Ok(self.list_drafts_for_active_context()?.len())
    }

    /// Discard a **DraftProposal** via the shared `DraftStore` (delete from SQLite).
    pub fn discard_draft(&mut self, id: &str) -> Result<(), StoreError> {
        self.store.discard_draft(id)?;
        if self.selected_draft_id.as_deref() == Some(id) {
            self.selected_draft_id = None;
        }
        Ok(())
    }

    /// Whether the «Entwürfe» rail should appear (Babelfish opt-in).
    pub fn drafts_rail_visible(&self) -> bool {
        crate::babelfish::babelfish_actions_visible(&self.config)
    }

    pub fn select_draft(&mut self, id: Option<&str>) {
        self.selected_draft_id = id.map(str::to_string);
    }

    pub fn selected_draft_id(&self) -> Option<&str> {
        self.selected_draft_id.as_deref()
    }

    /// Body preview for the selected draft (if still present under the active **Context**).
    pub fn selected_draft_preview(&self) -> Result<Option<String>, StoreError> {
        let Some(id) = self.selected_draft_id.as_deref() else {
            return Ok(None);
        };
        Ok(self
            .list_drafts_for_active_context()?
            .into_iter()
            .find(|d| d.id == id)
            .map(|d| d.body))
    }

    /// Accept a draft: prefill Composer (`ChatReply`) or Event-Editor (calendar kinds).
    /// Never calls `send_text` or calendar write; discards the draft after successful prefill.
    pub fn accept_draft(&mut self, id: &str) -> Result<(), StoreError> {
        let draft = self
            .list_drafts_for_active_context()?
            .into_iter()
            .find(|d| d.id == id)
            .ok_or_else(|| StoreError::new(format!("Draft not found: {id}")))?;

        match draft.kind {
            DraftProposalKind::ChatReply => {
                self.composer_prefill = Some(ComposerPrefill {
                    conversation_id: draft.conversation_id.clone(),
                    body: draft.body.clone(),
                });
                self.event_editor_prefill = None;
                self.section = HubSection::Chats;
            }
            DraftProposalKind::CalendarCreate | DraftProposalKind::CalendarUpdate => {
                let start = draft
                    .start_epoch_secs
                    .unwrap_or_else(|| Local::now().timestamp());
                let end = draft.end_epoch_secs.unwrap_or(start + 3_600);
                self.event_editor_prefill = Some(EventEditorPrefill {
                    event_id: draft.event_id.clone(),
                    title: draft.title.clone().unwrap_or_default(),
                    start_epoch_secs: start,
                    end_epoch_secs: end,
                    description: draft.description.clone(),
                    location: draft.location.clone(),
                });
                self.composer_prefill = None;
                self.section = HubSection::Calendar;
            }
        }

        self.store.discard_draft(id)?;
        if self.selected_draft_id.as_deref() == Some(id) {
            self.selected_draft_id = None;
        }
        Ok(())
    }

    /// Take Composer prefill once the UI has applied it to the input.
    pub fn take_composer_prefill(&mut self) -> Option<ComposerPrefill> {
        self.composer_prefill.take()
    }

    /// Take Event-Editor prefill once the UI has applied it to the editor.
    pub fn take_event_editor_prefill(&mut self) -> Option<EventEditorPrefill> {
        self.event_editor_prefill.take()
    }
}

/// Nav label for the «Entwürfe» rail, including badge count when non-zero.
pub fn drafts_rail_label(count: usize) -> String {
    format!("Entwürfe ({count})")
}

#[cfg(test)]
mod tests {
    use super::*;
    use xbabel_core::{AccountId, ContextFilter, ContextKind, DraftProposal, DraftProposalKind};
    use xbabel_store::{DraftStore, HubConfig, SqliteHubStore};

    fn sample_draft(id: &str, context_id: ContextKind, body: &str) -> DraftProposal {
        DraftProposal {
            id: id.into(),
            kind: DraftProposalKind::ChatReply,
            context_id,
            account_id: AccountId("acc-1".into()),
            conversation_id: Some("conv-1".into()),
            body: body.into(),
            event_id: None,
            title: None,
            start_epoch_secs: None,
            end_epoch_secs: None,
            description: None,
            location: None,
        }
    }

    fn boot_with_drafts(drafts: &[DraftProposal]) -> HubController {
        let mut store = SqliteHubStore::open_in_memory().expect("store");
        for draft in drafts {
            store.create_draft(draft).expect("seed draft");
        }
        HubController::boot(HubConfig::default(), Box::new(store)).expect("boot")
    }

    #[test]
    fn lists_drafts_for_active_context_only() {
        let mut hub = boot_with_drafts(&[
            sample_draft("draft-work", ContextKind::Work, "Work body"),
            sample_draft("draft-personal", ContextKind::Personal, "Personal body"),
        ]);
        hub.set_context_filter(ContextFilter::Work);

        let listed = hub.list_drafts_for_active_context().expect("list drafts");

        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, "draft-work");
        assert_eq!(listed[0].body, "Work body");
    }

    #[test]
    fn drafts_badge_count_matches_active_context_list() {
        let mut hub = boot_with_drafts(&[
            sample_draft("draft-work-a", ContextKind::Work, "A"),
            sample_draft("draft-work-b", ContextKind::Work, "B"),
            sample_draft("draft-personal", ContextKind::Personal, "P"),
        ]);
        hub.set_context_filter(ContextFilter::Work);

        assert_eq!(hub.drafts_badge_count().expect("badge"), 2);
    }

    #[test]
    fn discard_draft_removes_it_from_active_context_list() {
        let mut hub = boot_with_drafts(&[
            sample_draft("draft-keep", ContextKind::Work, "keep"),
            sample_draft("draft-gone", ContextKind::Work, "gone"),
        ]);
        hub.set_context_filter(ContextFilter::Work);

        hub.discard_draft("draft-gone").expect("discard");

        let listed = hub
            .list_drafts_for_active_context()
            .expect("list after discard");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, "draft-keep");
        assert_eq!(hub.drafts_badge_count().expect("badge"), 1);
    }

    #[test]
    fn drafts_rail_hidden_when_babelfish_disabled() {
        let hub = boot_with_drafts(&[]);
        assert!(!hub.drafts_rail_visible());
    }

    #[test]
    fn drafts_rail_visible_when_babelfish_enabled() {
        let store = SqliteHubStore::open_in_memory().expect("store");
        let config = HubConfig {
            babelfish: xbabel_store::BabelfishConfig {
                enabled: true,
                ..xbabel_store::BabelfishConfig::default()
            },
            ..HubConfig::default()
        };
        let hub = HubController::boot(config, Box::new(store)).expect("boot");
        assert!(hub.drafts_rail_visible());
    }

    #[test]
    fn select_draft_exposes_preview_body() {
        let mut hub = boot_with_drafts(&[sample_draft(
            "draft-preview",
            ContextKind::Work,
            "Preview me",
        )]);
        hub.set_context_filter(ContextFilter::Work);

        hub.select_draft(Some("draft-preview"));

        let preview = hub.selected_draft_preview().expect("preview");
        assert_eq!(preview.as_deref(), Some("Preview me"));
    }

    #[test]
    fn drafts_rail_label_includes_badge_when_count_nonzero() {
        assert_eq!(super::drafts_rail_label(3), "Entwürfe (3)");
    }

    #[test]
    fn accept_chat_reply_draft_prefills_composer_only() {
        let mut hub = boot_with_drafts(&[sample_draft(
            "draft-reply",
            ContextKind::Work,
            "Hallo aus dem Entwurf",
        )]);
        hub.set_context_filter(ContextFilter::Work);

        hub.accept_draft("draft-reply").expect("accept");

        let prefill = hub.take_composer_prefill().expect("composer prefill");
        assert_eq!(prefill.body, "Hallo aus dem Entwurf");
        assert_eq!(prefill.conversation_id.as_deref(), Some("conv-1"));
        assert!(hub.take_event_editor_prefill().is_none());
        assert_eq!(hub.section(), HubSection::Chats);
        assert!(
            hub.list_drafts_for_active_context()
                .expect("list after accept")
                .is_empty()
        );
    }

    #[test]
    fn accept_calendar_create_draft_prefills_event_editor_only() {
        let draft = DraftProposal {
            id: "draft-cal".into(),
            kind: DraftProposalKind::CalendarCreate,
            context_id: ContextKind::Work,
            account_id: AccountId("acc-1".into()),
            conversation_id: None,
            body: "Propose dentist".into(),
            event_id: None,
            title: Some("Dentist".into()),
            start_epoch_secs: Some(1_700_001_000),
            end_epoch_secs: Some(1_700_004_600),
            description: Some("Bring x-rays".into()),
            location: Some("Zurich".into()),
        };
        let mut hub = boot_with_drafts(&[draft]);
        hub.set_context_filter(ContextFilter::Work);
        let events_before = hub.visible_events().len();

        hub.accept_draft("draft-cal").expect("accept");

        let prefill = hub
            .take_event_editor_prefill()
            .expect("event editor prefill");
        assert_eq!(prefill.title, "Dentist");
        assert_eq!(prefill.start_epoch_secs, 1_700_001_000);
        assert_eq!(prefill.end_epoch_secs, 1_700_004_600);
        assert_eq!(prefill.description.as_deref(), Some("Bring x-rays"));
        assert_eq!(prefill.location.as_deref(), Some("Zurich"));
        assert!(prefill.event_id.is_none());
        assert!(hub.take_composer_prefill().is_none());
        assert_eq!(hub.section(), HubSection::Calendar);
        assert_eq!(hub.visible_events().len(), events_before);
        assert!(
            hub.list_drafts_for_active_context()
                .expect("list after accept")
                .is_empty()
        );
    }

    #[test]
    fn accept_calendar_update_draft_prefills_event_editor_with_event_id() {
        let draft = DraftProposal {
            id: "draft-cal-upd".into(),
            kind: DraftProposalKind::CalendarUpdate,
            context_id: ContextKind::Work,
            account_id: AccountId("acc-1".into()),
            conversation_id: None,
            body: "Move standup".into(),
            event_id: Some("ev-standup".into()),
            title: Some("Standup".into()),
            start_epoch_secs: Some(1_700_010_000),
            end_epoch_secs: Some(1_700_013_600),
            description: None,
            location: None,
        };
        let mut hub = boot_with_drafts(&[draft]);
        hub.set_context_filter(ContextFilter::Work);

        hub.accept_draft("draft-cal-upd").expect("accept");

        let prefill = hub
            .take_event_editor_prefill()
            .expect("event editor prefill");
        assert_eq!(prefill.event_id.as_deref(), Some("ev-standup"));
        assert_eq!(prefill.title, "Standup");
        assert!(hub.take_composer_prefill().is_none());
        assert_eq!(hub.section(), HubSection::Calendar);
    }
}
