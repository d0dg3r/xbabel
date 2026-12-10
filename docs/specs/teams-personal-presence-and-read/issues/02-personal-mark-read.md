# 02: Opening a Personal Conversation marks it read in Teams

**What to build:** `mark_read` on a Personal **Conversation** writes `PUT https://teams.live.com/api/chatsvc/consumer/v1/users/ME/conversations/<id>/properties?name=consumptionhorizon` with `{"consumptionhorizon": "<last arrival ms>;<now ms>;0"}` through the Personal page fetch, like Org's `mark_org_read`. See [spec](../spec.md), «Read».

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Provider: `mark_read` posts the PUT on the consumer path with the newest arrival time of that **Conversation**; the `ReadReceipts` gate is gone for Personal.
- [x] Provider: a refused PUT returns the **Provider** error.
- [x] Hub: opening a Personal **Conversation** in `HubController` reaches the Personal `mark_read`, and the row stays read after the next list refresh that carries the new horizon.
- [x] **Manual:** the phone account sends a message; opening the Personal **Conversation** in xbabel clears the unread dot, it stays cleared after a refresh, and the phone shows the message as seen. Result under `## Comments`; this check is what marks the route researched.

## Comments

- 2026-12-10 (agent, `feat/teams-personal-presence-read`): Implemented. `PersonalOperation::ReadReceipts` is researched in chatsvc; `chatsvc::Conversations::for_personal` puts the chatsvc base on `https://teams.live.com/api/chatsvc/consumer/v1/users/ME/conversations` (like `Messages::for_personal`). New module `crates/xbabel-teams/src/personal_chat/read.rs`: `mark_personal_read` writes `consumptionhorizon` = `<last arrival ms>;<now ms>;0` with `set_read_horizon` through the Personal page fetch (`PersonalLivePageFetchTransport::mark_read`, both the chatsvc and the live Session transport). The last arrival is the id of the newest line the live `latest_messages` loaded for that **Conversation** (the Hub opens the history before it marks read, as Org does); none loaded gives 0, as Org. Without a live page `mark_read` returns Unsupported, which the **Hub** treats as gated (it did the same with the old gate). `read_receipts` (the other side's read state, out of scope) now answers with the `read_receipts` surface gate, still NotResearched. Like Org, the PUT runs on the open path and a refused PUT fails the open with the **Provider** error.
  - Red before green (Provider, `crates/xbabel-teams/tests/personal_mark_read.rs`): `mark_read_puts_the_consumption_horizon_of_the_newest_arrival_on_the_consumer_path` (panicked at `expect`: `ProviderError { kind: NotResearched, message: "personal Teams operation `read_receipts` is not researched yet; capture teams.live.com first" }`). `a_refused_read_horizon_put_returns_the_provider_error` was green on its first run (the first cycle already passed the PUT answer up); checked that it bites: with the error swallowed in `mark_read` it fails. Vendor: `personal::protocol::tests::researched_ops_pass` (assertion failed for `ReadReceipts`).
  - Red before green (**Hub**, `controller::chats::tests::personal_presence_read`): `opening_a_personal_conversation_marks_it_read_and_the_row_stays_read_after_a_refresh` was written after the Provider slice; the scripted page drops the unread count only when the PUT carries the newest arrival. With `ReadReceipts` gated again in chatsvc it fails (the open returns the gate error), with the gate open it passes.
  - Changed on purpose: `ReadReceipts` left the unresearched list in `tests/personal_list_and_gate.rs` (file shrank, ceiling row updated).
  - Open: the manual check below; it is what marks the route researched, since the page never wrote a read horizon in the capture.
- 2026-12-10 (manual check, same accounts): a message from the phone set the unread dot; opening the **Conversation** in xbabel cleared it, it stayed cleared, and the phone showed the message as seen. The consumer `consumptionhorizon` PUT is researched by this effect. Separately, the **Conversation** then left the xbabel list until the next message from the phone: it carries `hidden: true` in Teams. That is [conversation-list-web-parity ticket 08](../../conversation-list-web-parity/issues/08-opening-a-hidden-personal-chat-unhides-it.md), not this ticket.
