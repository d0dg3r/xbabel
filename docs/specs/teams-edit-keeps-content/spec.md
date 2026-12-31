# Feature Spec: A Teams Edit Keeps the Content

**Status:** ready-for-human (01 done, owner check 02)

Fixes a data loss in «Bearbeiten» on Teams Org. Slack solved the same with `ChatLine::edit_locked` ([slack-message-actions](../slack-message-actions/issues/02-edit.md)).

## Tickets

- [01: An edit keeps the content](issues/01-an-edit-keeps-content.md) (`done`)
- [02: Owner live check](issues/02-owner-live-check.md) (`ready-for-human`)

## Problem Statement

Editing an own Teams Org message writes it again from the composer text. Links and line breaks survive, but mentions, images, **CodeBlock**s, files, cards and a reply quote are gone from the real message in Teams.

## Solution

An edit never silently loses content. A leading reply quote stays as it is, and the composer shows only the user's own words. A message holding anything else the plain text cannot carry offers no «Bearbeiten». If the message gained such content after the list was loaded, saving writes nothing and says why.

## User Stories

1. As a user, I want to fix a typo in a reply without losing the quote, so that the reply stays readable.
2. As a user, I want no «Bearbeiten» on a message with a mention, image, **CodeBlock**, file, card or table, so that saving cannot destroy it.
3. As a user, I want the other actions of such a message to stay, so that I can still reply, react and delete.
4. As a user, I want a sentence when a save is refused, so that I know to edit in Teams.
5. As a user, I want a message with emojis to stay editable, so that a smiley does not block a correction.

## Implementation Decisions

- The **Provider** sets `ChatLine::edit_locked` from the stored message. The **Hub** already offers no edit then.
- The rule is an allow list: plain text and formatting tags, links, emoji images and a reply quote can be written back. Any other element, any other `itemtype`, code, and the `mentions` property lock. An unknown element locks.
- Also locked: a horizontal rule, an `<a>` with an address that reads as no link, an unknown HTML entity, a tag that never ends, and any message type other than `Text` and `RichText/Html` (call events included).
- A `mentions` property is open only when missing, null, `""`, `[]` or `"[]"`. A `files` or `cards` property is also open when it is a list of objects: since teams-engine-upstream-wave-3 ticket 10 the engine sends both again. The mark of a listed card beside the words stays where it was.
- An emoji `alt` counts as a character only without letters.
- `ChatLine::own_text` holds what the composer shows where `body` also holds quoted words. The stream keeps showing `body`.
- The edit reads the original first, as before. A locked original is not written.
- A quote is kept byte for byte: a leading `blockquote` of type Reply, and an `attachment` element naming a message id, leading or trailing.
- Teams stores an emoji as an image whose `alt` is the character. It is written back as that character. An emoji image without a character locks.
- Plain inline formatting (bold, italic, lists) does not lock and is lost on saving, as before.
- Inline elements add no space when a message is read; table cells and unknown elements do.

## Testing Decisions

1. **Provider seam** (`xbabel-teams`, fake `MessageTransport`): which messages lock, what the composer gets, what is written.
2. **Hub seam** (`HubController` with a test **Provider**): composer text, offered actions, the refusal sentence.

Live Teams is the owner's check (ticket 02).

## Out of Scope

- Editing rich content (keeping mentions or images while changing words).
- Teams Personal edit, which is not researched.
