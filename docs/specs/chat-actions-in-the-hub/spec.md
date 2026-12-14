# Feature Spec: Chat Actions in the Hub

**Status:** done

Wave 5 of the [audit 2026-12-13](../../audit/2026-12-13-fehler-luecken-plan.md): C2, C3 and C4.

## Problem Statement

The Teams Org and Teams Personal chat **Provider**s can edit, delete and restore a message, react, reply with a quote and load older messages. The **Hub** offers none of it: `edit_open_message`, `soft_delete_open_message`, `undo_delete_open_message`, `add_open_reaction` and `load_older_open_lines` are called only from tests, and no message knows its id on screen. README and FEATURES.md already list these actions for Teams.

## Solution

- Clicking a message in the open **Conversation** or **Channel** selects it and shows its actions: «Antworten», and «Bearbeiten» and «Löschen» on your own messages, and three reactions (👍 ❤️ 😂).
- «Bearbeiten» puts the text into the composer with a «Nachricht bearbeiten · Abbrechen» bar; Enter saves the edit instead of sending a new message.
- «Antworten» shows «Antwort an <Name>: <Anfang>» above the composer; Enter sends a reply that quotes the message.
- «Löschen» deletes at once and shows «Nachricht gelöscht · Rückgängig».
- «Ältere Nachrichten laden» at the top of the stream loads the page before the oldest shown message.
- The actions are offered on Teams Org and Teams Personal **Account**s, whose **Provider**s implement them. Deleted messages offer none.

## Tickets

- [01: A selected message shows its actions; reactions](issues/01-message-actions.md) (`done`)
- [02: Edit through the composer](issues/02-edit.md) (`done`)
- [03: Delete with undo](issues/03-delete-undo.md) (`done`)
- [04: Reply with a quote](issues/04-reply.md) (`done`)
- [05: Load older messages](issues/05-older-messages.md) (`done`)

## User Stories

1. As a **Hub** user, I want to fix a typo in a message I sent.
2. As a **Hub** user, I want to delete a message I sent to the wrong **Conversation**, and take the delete back if I was wrong.
3. As a **Hub** user, I want to react with a thumbs-up without typing.
4. As a **Hub** user, I want to answer one message in a busy group so the others see what I answer.
5. As a **Hub** user, I want to read further back than the first page.

## Implementation Decisions

- `PreparedMessage` carries the message `id`.
- `controller/chats/message_actions.rs` holds the selection, the composer mode (`Edit` or `Reply`), the last delete for undo, and the action list. The UI asks the **Hub** for labels and calls `run_open_message_action`, `submit_open_composer`, `cancel_composer_mode`, `undo_open_delete` and `load_older_open_lines`.
- `submit_open_composer` replaces `send_open_text` at both send paths (Enter and the send button). Without a mode it is the plain send.
- A reply's quoted preview is the first 80 characters of the message.
- Reaction keys are Teams keys: `like`, `heart`, `laugh`.
- The mode and the selection are dropped when another **Conversation** opens; the undo bar belongs to its **Conversation**.

## Testing Decisions

- Controller tests with a recording chat **Provider** on a Teams Org **Account**: actions per own and other message, none for a deleted one or a Slack **Account**; edit, reply, delete, undo, reaction and older lines reach the **Provider**; labels in German and English.
- Source scans: both send paths call `submit_open_composer`; the stream draws the action bar, the composer bar, the undo bar and the older button.

## Out of Scope

- Mentions, GIF search and **ScheduledMessage**s: they need a picker each; a later spec.
- Removing a reaction, and showing who reacted.
- Moving these **Provider** calls off the window's event loop (audit wave 2).
