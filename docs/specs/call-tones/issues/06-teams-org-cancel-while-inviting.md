# 06: Hanging up an unanswered Teams Org Call stops the callee's ring

**What to build:** Bug from the same live test on 2026-12-10 as ticket 05: the user hung up in xbabel before the external callee answered, and the callee's phone kept ringing. The engine sends `POST epconv` and only learns the conversation (and its `leave` link) from that answer. Teams forwards the invitation to the callee before it answers, and the answer can take seconds (the engine's own trace notes about 7 s for the first call after a pause). A hangup in that window dropped the pending request: the **Call** had no conversation, so teardown sent no `leave` and the ring was never cancelled. The engine now keeps waiting for the answer after a hangup (within the 30 s setup step limit), leaves the new conversation with a cancel (`callTransactionEnd.code` 487), and then ends as `Cancelled`. Story 8 (silence after a cancel) is unchanged. See [spec](../spec.md).

**Blocked by:** 03

**Touches:** `vendor/teams-engine/crates/calling/src/call/invite.rs` (new), `vendor/teams-engine/crates/calling/src/call/setup.rs`, `vendor/teams-engine/crates/calling/src/call/mod.rs`

**Status:** ready-for-human

- [x] Teams engine: a hangup while `POST epconv` is still pending still sends `POST leave` with the cancel code to the conversation's `leave` link once Teams answers, and the **Call** ends as `Cancelled`. Test: `call::invite::tests::a_hangup_while_the_invitation_is_pending_cancels_the_ring_at_the_callee` in the `calling` crate. It drives the real invitation and leave requests through a `Session` over a recording tab transport that answers each page request when the test says so.
- [ ] **Manual:** A person places a Teams Org 1:1 **Call** to the external callee from the bug report, hangs up in xbabel within the first seconds while it still says «wählt», and sees the callee's phone stop ringing. Repeat once after it says «klingelt». The result is noted under `## Comments`.

## Comments

- 2026-12-10: Diagnosis. Confirmed from code: `setup_step` races a hangup against `create_conversation` and drops the request; `live.remote` is only set after the answer, and `tear_down` sends `leave` only when `live.remote` is set. Red evidence before the fix: the test panicked at `a hangup before Teams answered still leaves the conversation` after the epconv answer (no further page request within 5 s). Not confirmed: that the 00:27 hangup fell into this window. If the capture from ticket 05 shows `POST epconv` answered before the hangup and a `POST leave` without `leave failed`, the cancel reaches Teams and the callee's tenant ignores it; that needs a new ticket with the capture.
