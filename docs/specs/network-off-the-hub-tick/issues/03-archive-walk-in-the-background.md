# 03: The Org archive walk runs in the background

**What to build:** `ChatProvider` gains a background archive walk in the begin / pending / take shape. Teams Org walks every older `backwardLink` page on its own and returns the rows of the whole walk as one result. The **Hub** takes it on a tick and applies the hidden rule, the 183-day window and the prune of unseen **Conversation**s once. An inbox refresh no longer restarts the recheck walk; the recheck runs at most every 300 ticks. «Weitere laden…» starts the same background work for the next page of each **Account** that has one. The tick never calls `load_more_conversations`.

**Blocked by:** none

**Touches:** `crates/xbabel-core/src/contracts.rs`, `crates/xbabel-teams/src/org_chat/mod.rs`, `crates/xbabel-teams/src/org_chat/org_listing.rs`, `crates/xbabel-teams/src/org_chat/org_directory.rs`, `crates/xbabel-app/src/controller/chats/chat_list.rs`, `crates/xbabel-app/src/controller/chats/archive_walk.rs`, `crates/xbabel-app/src/controller/chats/open_conversation.rs`, `crates/xbabel-app/src/controller/chats/tests/`, `crates/xbabel-app/src/hub_tick.rs`, `crates/xbabel-app/src/ui_calendar/chat_list_column.rs`

**Status:** done

- [x] **Hub**: ticks with a counting fake `ChatProvider` that has older **Conversation**s never call `load_more_conversations`.
- [x] **Hub**: the older **Conversation**s appear in the Chats list on the tick that takes the finished walk, all at once.
- [x] **Hub**: an inbox refresh does not start a recheck; the recheck starts again after 300 ticks.
- [x] **Hub**: a **Conversation** the recheck no longer finds leaves the Chats list when the recheck result is taken.
- [x] **Hub**: a failed page keeps every **Conversation** already listed.
- [x] **Hub**: «Weitere laden…» returns at once and the next page appears when its background result is taken.
- [x] The «Weitere laden…» button in `ui_calendar/chat_list_column.rs` calls the **HubController** method the test drives.
- [x] **Provider** (Teams Org): the background walk follows `backwardLink` pages of a recorded `ChatListing` fixture and returns their rows in one result.
- [x] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.

## Comments

- Review fixes (2026-12-09), tests in `controller/chats/tests/archive_walk.rs` unless named:
  - A walk whose **Provider** was replaced or whose **Session** stopped is dropped unfinished; the archive is not marked walked and the first walk starts again on the new **Provider** (`a_replaced_provider_walks_its_archive_again`, `a_walk_whose_session_stopped_does_not_finish_the_archive`).
  - `take_background_archive_walk` returns an `ArchiveWalk`: the rows of every page walked plus the error of the page that ended it. Org keeps the pages before a failed page (`xbabel-teams/tests/org_archive_walk.rs` `org_background_walk_keeps_the_pages_before_a_failed_page`); the **Hub** lists them, shows the error, and leaves the archive unfinished (`a_failed_first_walk_keeps_the_conversations_walked_before_the_failed_page`).
  - The walk and the page-1 refresh are exclusive per **Account**: an inbox refresh during a walk reads no list (`an_inbox_refresh_during_the_first_walk_lists_no_older_conversation`); the recheck and «Weitere laden…» wait while a page-1 refresh is in flight (`the_recheck_waits_while_a_page_one_refresh_is_in_flight`, `load_more_starts_no_walk_while_a_page_one_refresh_is_in_flight`). The first walk needs no such guard: it only starts after the refresh was taken, and no refresh starts while it runs. All checks read in-memory state; nothing on the tick reaches the network.
