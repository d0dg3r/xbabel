# Feature Spec: Slack Message Actions

**Status:** ready-for-human (01–03 done, owner check 04)

Brings part of [chat-actions-in-the-hub](../chat-actions-in-the-hub/spec.md) to Slack. The Slack **Provider** stays [ADR-0011](../../adr/0011-slack-chat-provider.md).

## Tickets

- [01: Show and set reactions](issues/01-reactions.md) (`done`)
- [02: Edit an own message](issues/02-edit.md) (`done`)
- [03: Delete an own message after a question](issues/03-delete-with-question.md) (`done`)
- [04: Owner live check](issues/04-owner-live-check.md) (`ready-for-human`)

All tickets wait for PR #87 ([network-off-the-chat-mutations](https://github.com/d0dg3r/xbabel/pull/87)) merged into `main`.

## Problem Statement

The **Hub** lets the user react to, edit, and delete a message, but only on Teams. On Slack, clicking a message offers nothing, and reactions others left are invisible. A typo or a message in the wrong **Conversation** sends the user back to the Slack app.

## Solution

Selecting a Slack message offers 👍 ❤️ 😂, and on the user's own messages also «Bearbeiten» and «Löschen». Existing reactions show under the message. Slack cannot restore a deleted message, so «Löschen» first asks «Wirklich löschen?» and deletes on the second click. Reply is not offered: Slack files a reply under its parent message, where the **Hub** cannot show it yet.

## User Stories

1. As a user, I want to see the reactions on a Slack message with their counts, so that I know how others answered.
2. As a user, I want to react with 👍, ❤️, or 😂, so that I can answer without typing.
3. As a user, I want other standard emojis shown as emojis and custom ones as `:name:`, so that no reaction is hidden.
4. As a user, I want a missing reaction permission to show the Slack sentence, so that I know to extend my token.
5. As a user, I want reading, sending, editing, and deleting to work without that permission, so that an older token stays useful.
6. As a user, I want the Slack hint in **Settings** to name the new permission, so that a new token has it from the start.
7. As a user, I want to edit my own Slack message in the composer, so that I can fix a typo.
8. As a user, I want edited Slack messages marked as edited, so that a change is visible.
9. As a user, I want no «Bearbeiten» on a message with a mention or a labelled link, so that saving does not turn them into plain text.
10. As a user, I want to delete my own Slack message after one question, so that a slip of the mouse deletes nothing.
11. As a user, I want the question to go away when I select something else, so that a later click does not delete by surprise.
12. As a user, I want no edit or delete on messages of others, so that the **Hub** offers only what works.
13. As a user, I want a failed action to leave the message as it was and show the error, so that the stream stays true.
14. As a Teams user, I want my actions unchanged, including «Rückgängig» after a delete.
15. As a user, I want an action never to block the window.

## Implementation Decisions

- Each chat **Provider** states which message actions it offers; the default is none. Teams Org and Personal offer all of today's. Slack offers react, edit, and delete. The **Hub** stops asking for the **Provider** kind to decide this. «Ältere Nachrichten laden» stays Teams only.
- Actions run through the one background pair of PR #87. No new method pair per action, and no Slack call on the UI side.
- Slack Web API: `reactions.add`, `chat.update`, `chat.delete`. A reaction Slack reports as already set counts as success.
- The three offered reactions map to the Slack names `+1`, `heart`, and `joy`. A skin tone shows as the base emoji.
- Counts come from the count Slack sends, not from its list of users, which can be cut short.
- User scopes gain `reactions:write`, in sign-in and in the **Settings** hint. An existing token is not refused; `missing_scope` maps to the catalog sentence that exists.
- An edit starts from the shown text and escapes `&`, `<`, and `>` when saved. A bare web address is saved as `<address>`, so it stays a link.
- Where Slack's rules are unclear the **Hub** offers less: no edit for a message with a file or a `subtype`, no edit or delete for a system notice, and no line for a deleted message that left a `tombstone`.
- «Löschen» on a **Provider** that cannot restore asks first. The first click changes the label to «Wirklich löschen?»; the second deletes. Selecting another message, clearing the selection, or leaving the **Conversation** resets it. After success the line leaves the stream.
- After a successful action the open **Conversation** refreshes in the background.
- No glossary change. No new ADR.

## Testing Decisions

A good test checks offered actions, shown results, and sent requests, not internals.

1. **Hub seam:** `HubController` with a test Slack **Provider**. Covers offered actions, the delete question, edit through the composer, errors, and unchanged Teams actions. A visible control also needs a test of the shell source.
2. **Slack Provider seam:** mock HTTP. Covers reaction mapping, counts, request bodies, escaping, and `missing_scope`.

Prior art: the message action tests and the Slack mock HTTP tests. Live Slack is the owner's check, not a CI gate.

## Out of Scope

- Slack replies, sending or showing.
- Taking a reaction back, and a full emoji picker.
- Images of custom emojis.
- Editing messages with mentions or labelled links.
- Actions for Matrix, Nextcloud Talk, and IPC plugins.

## Further Notes

- The PR #87 branch predates the message actions in the **Hub** and must first be brought up to date with `main`.
