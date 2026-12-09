//! The tray **Presence** choice round keeps its own bookkeeping: begin, note an answer,
//! settle (review-follow-ups ticket 01).

use super::super::PresenceChoiceRound;
use xbabel_core::{AccountId, ProviderError};

fn org() -> AccountId {
    AccountId("teams-org".into())
}

fn personal() -> AccountId {
    AccountId("teams-personal".into())
}

#[test]
fn a_round_settles_once_every_awaited_account_answered() {
    let mut round = PresenceChoiceRound::default();
    let sequence = round.begin(vec![org(), personal()]);

    round.note_answer(&org(), sequence, Ok(()));
    assert!(round.settle().is_none());
    round.note_answer(&personal(), sequence, Err(ProviderError::new("refused")));

    let settled = round.settle().expect("settled");
    assert!(settled.any_accepted);
    assert_eq!(settled.rejected, vec![personal()]);
}

#[test]
fn an_answer_to_an_older_choice_leaves_the_round_open() {
    let mut round = PresenceChoiceRound::default();
    let older = round.begin(vec![org()]);
    round.begin(vec![org()]);

    round.note_answer(&org(), older, Ok(()));

    assert!(round.is_open());
}

#[test]
fn a_detached_account_no_longer_holds_the_round() {
    let mut round = PresenceChoiceRound::default();
    let sequence = round.begin(vec![org(), personal()]);
    round.note_answer(&org(), sequence, Err(ProviderError::new("refused")));

    round.drop_detached(|account_id| account_id == &org());

    let settled = round.settle().expect("settled");
    assert!(!settled.any_accepted);
}
