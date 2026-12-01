# 01: Conversation list and presence from the Teams page

**What to build:** A signed-in Teams **Session** fills the Chats list. 1:1 chats, group chats, and muted chats show title, unread count, latest line, and presence. Channels stay out. If the page services are not ready, the refresh fails and the cached list stays.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] The page bridge returns the conversation list the Hub already parses, including a muted chat and without channels.
- [x] The conversation id is the thread id from the row, not the element id.
- [x] Account presence comes from the page service bag. A row can carry its own presence.
- [x] When the service bag cannot be dereferenced, the list call fails instead of returning an empty inbox.
- [x] A live refresh evaluates that bridge in the Teams page. The test uses a fixture page and the existing parsers, with no browser and no tokens on disk.
