# Feature Spec: Screen Readers

**Status:** ready-for-agent

## Tickets

- [01: The Conversation list is read and pressed](issues/01-conversation-list.md) (`ready-for-agent`)
- [02: The messages of the stream are read](issues/02-stream.md) (`ready-for-agent`)
- [03: The composer and the message actions have names](issues/03-composer-and-message-actions.md) (`ready-for-agent`)
- [04: The Call Cockpit has names](issues/04-call-cockpit.md) (`ready-for-agent`)
- [05: Every other surface has names](issues/05-other-surfaces.md) (`ready-for-agent`)
- [06: Owner check with Orca](issues/06-owner-check-with-orca.md) (`ready-for-human`)

## Problem Statement

A person who cannot see the **Hub** cannot use it. A screen reader finds the window and almost nothing in it: rows, icons and messages are drawn, but say neither what they are nor what they are called. Text in the window does not arrive either.

## Solution

Every control and every message has a role, a name and, where it has one, a state, in the **InterfaceLanguage**. A press by the screen reader does the same as a click. The surfaces follow in the order of use: **Conversation** list and stream first, then the **Call Cockpit**, then the rest.

## User Stories

1. As a blind user, I want each row of the **Conversation** list read with its name, whether it is unread and its latest line, so that I know where to go.
2. As a blind user, I want to open a row by pressing it from the screen reader, so that I need no mouse.
3. As a blind user, I want to hear which row is open.
4. As a blind user, I want each message read as author, time and text, so that I can follow a **Conversation**.
5. As a blind user, I want to hear what a message carries besides text: picture, file, voice message, card, reactions, «bearbeitet», «gelöscht».
6. As a blind user, I want the buttons of a message and of the composer to have names, so that I can answer, edit and send.
7. As a blind user, I want mute, camera, share and hang up to have names and to say whether they are on, so that nobody hears me by mistake.
8. As a blind user, I want an incoming **Call** to be read with the name of the caller.
9. As a user without a screen reader, I want no difference in look and speed.

## Implementation Decisions

- The published toolkit is enough; no patched copy. The [spike](../../../spikes/screen-reader/README.md) read a list, a row, its selection and a message on Linux, and pressed a row.
- An element with a click and no role does not exist for a screen reader. An own control therefore goes through one helper of the shell that takes id, role and name together. A new control cannot forget one of them.
- Controls of the toolkit (`Button`, `Input`, tabs, menus) bring their role. They need a name where they show only an icon.
- Names are catalog texts in both languages. An icon with a tooltip uses the text of the tooltip.
- The sentence for a row or a message is put together in the controller, not in the shell, and tested there.
- A message is one stop with one sentence. Its links and buttons are stops inside it.
- A row is a list item with position and count. The open row is the selected one.
- No setting. The toolkit builds the tree only while a screen reader asks for it.

## Testing Decisions

1. **Name seam:** a headless window has no tree in the published toolkit. The helper registers each control with the toolkit's `.test_support()`, and a test of the **Hub** view reads role, name, state and place of a control from there. A control of the surface without a name fails that test.
2. **Sentence seam:** `HubController` returns the sentence of a row and of a message, in both languages.
3. **Guardrail:** `scripts/check-agent-guardrails.sh` counts clicks on elements without a role per `ui_*` file against an allowlist that only shrinks. It starts with the state of ticket 01, so no new nameless control comes in while the later tickets wait.
4. **Real tree:** the spike script reads the real window over AT-SPI on an own X server. It is a tool for the tickets, not part of the gate.

## Out of Scope

- Windows and macOS, until xbabel runs there.
- The pages inside a **MeetingStage** and a sign-in window: the browser reads those itself.
- An own speech output.
- Keyboard paths that do not exist yet. A press by the screen reader works without them; missing shortcuts get their own ticket.
- Announcing an arriving message on its own. The toolkit part for it was not tried.

## Further Notes

Upstream did the same work in `802b37bd`, `00e16897`, `750d3147`, `b242113e` and `57a4faf7`, on a patched copy of the toolkit. Its sentences and its order are a source; its test access is not available to us.
