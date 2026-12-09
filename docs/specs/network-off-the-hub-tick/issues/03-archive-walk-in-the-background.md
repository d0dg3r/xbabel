# 03: The Org archive walk runs in the background

**What to build:** `ChatProvider` gains a background archive walk in the begin / pending / take shape. Teams Org walks every older `backwardLink` page on its own and returns the rows of the whole walk as one result. The **Hub** takes it on a tick and applies the hidden rule, the 183-day window and the prune of unseen **Conversation**s once. An inbox refresh no longer restarts the recheck walk; the recheck runs at most every 300 ticks. «Weitere laden…» starts the same background work for the next page of each **Account** that has one. The tick never calls `load_more_conversations`.

**Blocked by:** none

**Touches:** `crates/xbabel-core/src/contracts.rs`, `crates/xbabel-teams/src/org_chat/mod.rs`, `crates/xbabel-teams/src/org_chat/org_listing.rs`, `crates/xbabel-app/src/controller/chats/chat_list.rs`, `crates/xbabel-app/src/controller/chats/open_conversation.rs`, `crates/xbabel-app/src/controller/chats/tests/`, `crates/xbabel-app/src/hub_tick.rs`, `crates/xbabel-app/src/ui_calendar/chat_list_column.rs`

**Status:** ready-for-agent

- [ ] **Hub**: ticks with a counting fake `ChatProvider` that has older **Conversation**s never call `load_more_conversations`.
- [ ] **Hub**: the older **Conversation**s appear in the Chats list on the tick that takes the finished walk, all at once.
- [ ] **Hub**: an inbox refresh does not start a recheck; the recheck starts again after 300 ticks.
- [ ] **Hub**: a **Conversation** the recheck no longer finds leaves the Chats list when the recheck result is taken.
- [ ] **Hub**: a failed page keeps every **Conversation** already listed.
- [ ] **Hub**: «Weitere laden…» returns at once and the next page appears when its background result is taken.
- [ ] The «Weitere laden…» button in `ui_calendar/chat_list_column.rs` calls the **HubController** method the test drives.
- [ ] **Provider** (Teams Org): the background walk follows `backwardLink` pages of a recorded `ChatListing` fixture and returns their rows in one result.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
