use xbabel_babelfish::{
    create_summary_draft, create_translate_draft, DraftTarget, FakeBabelfishLlm,
};
use xbabel_core::{AccountId, ContextKind, DraftProposalKind};
use xbabel_store::{DraftStore, SqliteHubStore};

#[test]
fn summary_helper_writes_chat_reply_draft_via_store() {
    let mut store = SqliteHubStore::open_in_memory().expect("open in-memory store");
    let llm = FakeBabelfishLlm;
    let target = DraftTarget {
        id: "draft-summary-1".into(),
        context_id: ContextKind::Work,
        account_id: AccountId("acc-matrix".into()),
        conversation_id: Some("conv-1".into()),
    };

    let draft = create_summary_draft(
        &llm,
        &mut store,
        &target,
        "Alice: ship Friday\nBob: ack",
    )
    .expect("create summary draft");

    assert_eq!(draft.id, "draft-summary-1");
    assert_eq!(draft.kind, DraftProposalKind::ChatReply);
    assert_eq!(draft.context_id, ContextKind::Work);
    assert_eq!(draft.account_id, AccountId("acc-matrix".into()));
    assert_eq!(draft.conversation_id.as_deref(), Some("conv-1"));
    assert_eq!(draft.body, "[fake-summary] Alice: ship Friday\nBob: ack");

    let listed = store
        .list_drafts_by_context(ContextKind::Work)
        .expect("list drafts");
    assert_eq!(listed, vec![draft]);
}

#[test]
fn translate_helper_writes_chat_reply_draft_via_store() {
    let mut store = SqliteHubStore::open_in_memory().expect("open in-memory store");
    let llm = FakeBabelfishLlm;
    let target = DraftTarget {
        id: "draft-translate-1".into(),
        context_id: ContextKind::Personal,
        account_id: AccountId("acc-slack".into()),
        conversation_id: Some("conv-dm".into()),
    };

    let draft = create_translate_draft(
        &llm,
        &mut store,
        &target,
        "Ship on Friday",
        "de-CH",
    )
    .expect("create translate draft");

    assert_eq!(draft.id, "draft-translate-1");
    assert_eq!(draft.kind, DraftProposalKind::ChatReply);
    assert_eq!(draft.context_id, ContextKind::Personal);
    assert_eq!(draft.body, "[fake-translate:de-CH] Ship on Friday");

    let listed = store
        .list_drafts_by_context(ContextKind::Personal)
        .expect("list drafts");
    assert_eq!(listed, vec![draft]);
}
