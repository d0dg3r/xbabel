use xbabel_core::{AccountId, ContextKind, DraftProposal, DraftProposalKind};
use xbabel_store::{DraftStore, SqliteHubStore};

#[test]
fn creates_chat_reply_draft_and_lists_it_by_context() {
    let mut store = SqliteHubStore::open_in_memory().expect("open in-memory sqlite store");

    let draft = DraftProposal {
        id: "draft-1".into(),
        kind: DraftProposalKind::ChatReply,
        context_id: ContextKind::Work,
        account_id: AccountId("acc-matrix".into()),
        conversation_id: Some("conv-1".into()),
        body: "Sure — propose a time.".into(),
        event_id: None,
        title: None,
        start_epoch_secs: None,
        end_epoch_secs: None,
        description: None,
        location: None,
    };

    store.create_draft(&draft).expect("create draft");

    let listed = store
        .list_drafts_by_context(ContextKind::Work)
        .expect("list by context");

    assert_eq!(listed, vec![draft]);
}

#[test]
fn list_drafts_filters_by_context() {
    let mut store = SqliteHubStore::open_in_memory().expect("open in-memory sqlite store");

    let work = DraftProposal {
        id: "draft-work".into(),
        kind: DraftProposalKind::ChatReply,
        context_id: ContextKind::Work,
        account_id: AccountId("acc-work".into()),
        conversation_id: Some("conv-work".into()),
        body: "Work reply".into(),
        event_id: None,
        title: None,
        start_epoch_secs: None,
        end_epoch_secs: None,
        description: None,
        location: None,
    };
    let personal = DraftProposal {
        id: "draft-personal".into(),
        kind: DraftProposalKind::ChatReply,
        context_id: ContextKind::Personal,
        account_id: AccountId("acc-personal".into()),
        conversation_id: Some("conv-personal".into()),
        body: "Personal reply".into(),
        event_id: None,
        title: None,
        start_epoch_secs: None,
        end_epoch_secs: None,
        description: None,
        location: None,
    };

    store.create_draft(&work).expect("create work draft");
    store
        .create_draft(&personal)
        .expect("create personal draft");

    let listed = store
        .list_drafts_by_context(ContextKind::Personal)
        .expect("list personal");

    assert_eq!(listed, vec![personal]);
}

#[test]
fn discard_removes_draft_from_list() {
    let mut store = SqliteHubStore::open_in_memory().expect("open in-memory sqlite store");

    let draft = DraftProposal {
        id: "draft-discard".into(),
        kind: DraftProposalKind::ChatReply,
        context_id: ContextKind::Work,
        account_id: AccountId("acc-matrix".into()),
        conversation_id: Some("conv-1".into()),
        body: "Will discard".into(),
        event_id: None,
        title: None,
        start_epoch_secs: None,
        end_epoch_secs: None,
        description: None,
        location: None,
    };

    store.create_draft(&draft).expect("create draft");
    store.discard_draft("draft-discard").expect("discard draft");

    let listed = store
        .list_drafts_by_context(ContextKind::Work)
        .expect("list after discard");

    assert!(listed.is_empty());
}

#[test]
fn persists_drafts_across_reopen_of_same_db() {
    let dir = tempfile::tempdir().expect("create tempdir");
    let db_path = dir.path().join("hub.sqlite");

    let draft = DraftProposal {
        id: "draft-persist".into(),
        kind: DraftProposalKind::ChatReply,
        context_id: ContextKind::Work,
        account_id: AccountId("acc-matrix".into()),
        conversation_id: Some("conv-1".into()),
        body: "Survives reopen".into(),
        event_id: None,
        title: None,
        start_epoch_secs: None,
        end_epoch_secs: None,
        description: None,
        location: None,
    };

    {
        let mut store = SqliteHubStore::open(&db_path).expect("open sqlite store");
        store.create_draft(&draft).expect("create draft");
    }

    let store = SqliteHubStore::open(&db_path).expect("reopen sqlite store");
    let listed = store
        .list_drafts_by_context(ContextKind::Work)
        .expect("list after reopen");

    assert_eq!(listed, vec![draft]);
}

#[test]
fn creates_calendar_create_draft_with_calendar_fields() {
    let mut store = SqliteHubStore::open_in_memory().expect("open in-memory sqlite store");

    let draft = DraftProposal {
        id: "draft-cal-create".into(),
        kind: DraftProposalKind::CalendarCreate,
        context_id: ContextKind::Personal,
        account_id: AccountId("acc-caldav".into()),
        conversation_id: None,
        body: "Propose dentist follow-up".into(),
        event_id: None,
        title: Some("Dentist follow-up".into()),
        start_epoch_secs: Some(1_700_001_000),
        end_epoch_secs: Some(1_700_004_600),
        description: Some("Bring x-rays".into()),
        location: Some("Zurich".into()),
    };

    store.create_draft(&draft).expect("create calendar draft");

    let listed = store
        .list_drafts_by_context(ContextKind::Personal)
        .expect("list calendar drafts");

    assert_eq!(listed, vec![draft]);
}

#[test]
fn creates_calendar_update_draft_with_event_id() {
    let mut store = SqliteHubStore::open_in_memory().expect("open in-memory sqlite store");

    let draft = DraftProposal {
        id: "draft-cal-update".into(),
        kind: DraftProposalKind::CalendarUpdate,
        context_id: ContextKind::Work,
        account_id: AccountId("acc-outlook".into()),
        conversation_id: None,
        body: "Move standup to 10:00".into(),
        event_id: Some("ev-standup".into()),
        title: Some("Standup".into()),
        start_epoch_secs: Some(1_700_010_000),
        end_epoch_secs: Some(1_700_013_600),
        description: None,
        location: None,
    };

    store
        .create_draft(&draft)
        .expect("create calendar update draft");

    let listed = store
        .list_drafts_by_context(ContextKind::Work)
        .expect("list calendar update drafts");

    assert_eq!(listed, vec![draft]);
}
