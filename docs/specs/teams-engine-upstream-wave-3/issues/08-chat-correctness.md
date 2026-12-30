# 08: Chat: nothing is lost or shown wrong

**Status:** done

**Touches:** vendor/teams-engine/crates/chatsvc, crates/xbabel-teams

## What to build

`acc3aaff` lets an edit keep files, cards and importance. Today we lose nothing, because we offer no «Bearbeiten» on such a message ([teams-edit-keeps-content](../../teams-edit-keeps-content/spec.md)); with it we could allow the edit. A refused reaction goes out under its other name; unread marks and hidden chats hold.

## Commits

- `db368388` fix(sidebar): moving a chat between sections after a conflict no longer leaves it in both (#1461)
- `4788ab59` fix(chat): hiding a new chat that Teams does not know yet no longer fails with HTTP 404 (#527)
- `a3209567` fix(chat): a reaction Teams refuses under one name is sent under its other one
- `a9fab1d4` test(chat): the refused reaction test compiles
- `5c2aa523` fix(chats): the chat list names audio meetings and added bots, as Teams does
- `dca2432e` fix(mentions): the @ picker in a channel lists the bots of the team
- `2ef98cc3` fix(channels): a shared channel of a team you are not in shows in the list
- `1e083ba5` fix(chat): stop sending a signal that Teams does not send when you stop typing
- `acc3aaff` fix(chat): editing a message keeps its files, cards, link previews and importance
- `ac8acc65` fix(channels): a reply sent to Conversation and channel shows in the channel (#1835)
- `f9efc9a5` fix(accounts): two accounts in one process keep their chats and calendars apart
- `fdfebbb8` fix(chat): a chat marked as unread on another device stays unread here (#2184)
- `b025be0a` fix(chat): an app keeps its coloured icon when you open a chat
- `3e1cd1a6` fix(agents): a chat or channel that forbids copying stays closed to agents

## Acceptance criteria

- [x] Every commit above is taken, adapted or skipped with a reason in the ledger
- [x] Upstream tests that come with a commit are green in the `calling`, `session` and `chatsvc` crates
- [x] Existing **Hub** and **Provider** tests stay green in the workspace run; where a commit and our own tests disagree, our tests win and the ledger says so

## Notes

- `f9efc9a5` is skipped: our calendars never shared the route between two **Account**s.
- `93382e8c` (a move keeps every section) and `c81f6f64` (reading the copy rule) came along, two commits build on them.
- An edit now sends files, cards, previews and importance again, and what a reply quotes. The **Hub** still locks the edit of a message with a file or a card; that lock can go now for them.
- Not used by the **Hub** yet: the copy rule of a **Conversation**.
