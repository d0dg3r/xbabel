# The Conversation List Follows the Teams Web Window

The **Hub** lists a Teams **Conversation** only when the Teams web client would list it. A **Conversation** whose last activity is more than 183 days older than the newest activity in the **Hub** leaves the list unless it is pinned. A **Conversation** that Teams marks hidden, deleted (`clearHistoryTime` at or after the last message) or empty leaves the list on both Org and Personal. A **Conversation** the **Provider** no longer lists also leaves the cache. This replaces the part of ADR-0022 that keeps every older chat already walked.

The 183 days are observed, not documented by Microsoft. On 2026-12-07 the Org web client's Chats section ended at a **Conversation** last active on 2026-06-09, and the newest **Conversation** it left out was last active on 2026-05-26. A pinned (Favorites) **Conversation** last active on 2026-05-10 was still shown. Measured with a differential loop of raw chatsvc / CSA rows against the web client's own chat tree: 150 extra **Conversation**s in the **Hub**, all explained by these rules.

## Considered Options

- **Keep the full archive (ADR-0022):** rejected. The **Hub** showed 153 Org **Conversation**s where the web client showed 21, and the user reads the web client as the truth.
- **A «Weitere laden…» for chats older than the window:** rejected for now. Nobody asked for it. Teams search still finds old chats.
- **Count the window from the wall clock:** rejected. For an active user the newest activity is now, so the list is the same. The wall clock made the list depend on the day a test runs, and fixtures with old epochs emptied it. A user idle for six months still sees their last six months instead of an empty list.
- **Stop walking older pages:** rejected. The walk was taken to be cheap, and a **Conversation** that gets a new message comes back into the window without a refresh.

## Consequences

- The Org walk from ADR-0022 still runs. The window is a list rule in the **Hub**, not a fetch limit.
- A **Conversation** with no known activity time stays listed, so a cold start from cache does not empty the list before the **Session** answers. With no activity known at all, nothing is cut.
- The window is one rule beside the hidden rule in the visible **Conversation** list, so Chats, Groups, the unread badges and **Today** agree.
- Pinned means what the web client shows under Favorites: `properties.favorite` on the chatsvc row, or membership in the CSA folder «Favorites». New Teams writes only the folder. A failed first folder read counts as not pinned; a failed read on a later refresh keeps the last folder read. Neither fails the list.
- If Microsoft changes its window, the constant changes. It is not a setting.
- Spec: `docs/specs/conversation-list-web-parity/spec.md`.

## Amendment 2026-12-09: the walk is not cheap

Measured with `scripts/dev/frame-budget.sh`, the walk cost 450–1200 ms per page on the **Hub**'s one-second tick, and every inbox refresh started the recheck walk again: 3–7 s of frozen window every 15 s. The **Hub** still walks the Org archive, but in the background, and takes the whole walk as one result. The recheck that prunes **Conversation**s the **Provider** no longer lists runs at most every five minutes, so such a **Conversation** can stay listed up to five minutes longer. Spec: `docs/specs/network-off-the-hub-tick/spec.md`.

## Amendment 2026-12-10: a hidden Personal chat comes back while unread

A Personal CSA row keeps `hidden: true` after the user once hid the chat, also when a new message arrives. The web client lists such a row again while it carries `isRead: false`; a hidden row that is read stays out. The Personal **Provider** follows that: `hidden: true` hides a row only while it is not `isRead: false`. This is the Personal counterpart of the Org rule, where a hidden chat returns once its last message is newer than the hide time. Ticket: `docs/specs/conversation-list-web-parity/issues/07-personal-hidden-chat-returns-on-unread.md`.

## Amendment 2026-12-10 (evening): Personal `hidden: true` is no filter

A freshly loaded Teams web page (Personal account) lists CSA rows that carry `hidden: true` under «Chats», read or unread, quarantined or not. The amendment above read a stale web list. The Personal **Provider** therefore leaves out only `isEmptyConversation: true`; `hidden: true` keeps a row listed. xbabel sends no «show again» request for such a row: Teams answered 200 and kept `hidden: true`. The Org hidden rule is unchanged. Ticket: `docs/specs/conversation-list-web-parity/issues/08-personal-list-follows-teams-web-hidden.md`.
