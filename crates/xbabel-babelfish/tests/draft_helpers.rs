use xbabel_babelfish::{DraftTarget, store_answer_draft};
use xbabel_core::{AccountId, ContextKind, DraftProposalKind};
use xbabel_store::{DraftStore, SqliteHubStore};

#[test]
fn an_answer_of_the_model_is_stored_as_a_chat_reply_draft() {
    let mut store = SqliteHubStore::open_in_memory().expect("open in-memory store");
    let target = DraftTarget {
        id: "draft-summary-1".into(),
        context_id: ContextKind::Work,
        account_id: AccountId("acc-matrix".into()),
        conversation_id: Some("conv-1".into()),
    };

    let draft = store_answer_draft(&mut store, &target, "ship Friday".into()).expect("draft");

    assert_eq!(draft.id, "draft-summary-1");
    assert_eq!(draft.kind, DraftProposalKind::ChatReply);
    assert_eq!(draft.context_id, ContextKind::Work);
    assert_eq!(draft.account_id, AccountId("acc-matrix".into()));
    assert_eq!(draft.conversation_id.as_deref(), Some("conv-1"));
    assert_eq!(draft.body, "ship Friday");
    let listed = store
        .list_drafts_by_context(ContextKind::Work)
        .expect("list drafts");
    assert_eq!(listed, vec![draft]);
}
