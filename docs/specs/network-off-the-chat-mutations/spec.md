# Feature Spec: Chat Actions Leave the UI Side

**Status:** ready-for-agent. Eleven tickets under `issues/`: 01 ∥ 06; 01 → 03 → 02; 01 → 04 ∥ 05; 01 + 06 → 07; 04 + 05 + 07 → 08; 01 + 03 → 09; all → 10 → 11 (owner acceptance).

Follows [network-off-the-hub-tick](../network-off-the-hub-tick/spec.md) and [network-off-the-ui-callbacks](../network-off-the-ui-callbacks/spec.md), which moved the tick and the sync callbacks off the network but left the click paths. Wave 2 of the [audit of 2026-12-13](../../audit/2026-12-13-fehler-luecken-plan.md) (findings A18, A19, A29). Decisions: [ADR-0038](../../adr/0038-chat-actions-through-one-background-pair.md).

## Problem Statement

The **Hub** freezes when the user talks. Pressing Enter in the composer waits for the **Provider** to send the message, then for a second request that clears the typing state: two network round trips before the window answers again. When a Teams **Session** has to renew its access first, the window freezes for up to a minute. Clicking a **Conversation** or a **Channel** freezes the window while its messages load and while it is marked read.

Slack, Matrix, Nextcloud Talk and IPC plugin **Account**s are worse. The **Hub** asks each of them for its health over the network on the one-second tick, and every fifteen seconds it fetches their whole **Conversation** list there. A slow Slack or Matrix server makes the whole **Hub** stutter, in every section.

A sent message appears only after the **Provider** accepted it, so the user stares at a frozen composer instead of their message. When the send fails, nothing in the **Conversation** shows which message did not go out; only a general chat notice appears. After a reload, a sent message can take the place of an earlier one, because its local id is built from the number of lines.

`CODING_STANDARDS.md` already forbids all of this («No waiting on the UI side»). Review did not catch the click paths.

## Solution

No chat action waits on the UI side. The **Hub** starts every chat action in the background and applies its result when it lands.

Enter clears the composer and shows the message at once as a **PendingMessage**, marked as sending. When the **Provider** confirms it, the mark goes and the line becomes the **Provider**'s message. When the **Provider** refuses it, the line stays, marked as not sent, with Retry and Discard; the text is never lost. Messages sent quickly one after another reach the **Conversation** in the order they were written.

Opening a **Conversation** or a **Channel** shows the lines the **Hub** already holds at once, with a loading mark, and the full set of messages appears when it lands. Marking it read happens in the background.

Slack, Matrix, Nextcloud Talk and IPC plugins run behind one background worker per **Account**. The tick reads their last known list and health and never reaches their servers.

## User Stories

1. As a user, I want Enter in the composer to answer at once, so that typing a message never freezes the **Hub**.
2. As a user, I want my message to appear in the **Conversation** the moment I press Enter, so that I see what I sent without waiting.
3. As a user, I want a message that is still on its way to look different from a delivered one, so that I know it has not arrived yet.
4. As a user, I want the sending mark to go once the **Provider** confirms the message, so that the **Conversation** looks like the web client after delivery.
5. As a user, I want a message the **Provider** refused to stay in the **Conversation**, marked as not sent, so that I know exactly which message did not go out.
6. As a user, I want Retry on a message that was not sent, so that I can send it again without retyping.
7. As a user, I want Discard on a message that was not sent, so that I can drop it when it no longer matters.
8. As a user, I want the composer emptied the moment I press Enter, so that I can write my next message while the first is still sending.
9. As a user who sends three messages quickly, I want them to arrive in the order I wrote them, so that the **Conversation** reads correctly for everyone.
10. As a user whose first of three quick messages fails, I want the other two still sent, so that one failure does not block the rest.
11. As a user, I want each sent message to appear once, never twice, when the **Provider**'s own copy arrives through the live connection, so that the **Conversation** is not cluttered with duplicates.
12. As a user, I want a sent message never to replace an earlier message after a reload, so that the **Conversation** history stays whole.
13. As a user whose Teams **Session** is renewing its access, I want the **Hub** to stay responsive while my message waits, so that a renewal never freezes the window for a minute.
14. As a user, I want a message whose send is slow to stay marked as sending until the **Provider** answers, so that Retry never sends it twice.
15. As a user, I want clicking a **Conversation** to show it at once, so that switching **Conversation**s never freezes the **Hub**.
16. As a user, I want the lines the **Hub** already holds shown while the rest load, with a visible loading mark, so that I can start reading at once.
17. As a user, I want the messages to appear as soon as they have loaded, not up to a second later, so that opening feels immediate.
18. As a user who opens **Conversation** A and then B before A has loaded, I want B to stay on screen when A's messages land, so that a late answer never pulls me back.
19. As a user, I want A's messages kept once they land, so that A opens with them next time.
20. As a user whose **Conversation** fails to load, I want the open **Conversation** to say so with Retry in place of the loading mark, so that I know why it is empty and can try again.
21. As a user, I want opening a **Channel** to behave like opening a **Conversation**, so that both answer at once.
22. As a user, I want a **Conversation** marked read without the **Hub** waiting for it, so that opening it is not slowed by the read mark.
23. As a user, I want the chat in a running **Call** to send without freezing the **Call** window, so that writing during a **Call** never stalls the **Call** cockpit.
24. As a user who gives **TranscriptConsent** through a chat message, I want that message to go out in the background like any other, so that consent never freezes the window.
25. As a user with a Slack **Account**, I want the **Hub** to stay responsive when Slack is slow, so that one slow server never stalls every section.
26. As a user with a Matrix **Account**, I want the same, so that a slow homeserver never stalls the **Hub**.
27. As a user with a Nextcloud Talk **Account**, I want the same, so that a slow Nextcloud never stalls the **Hub**.
28. As a user with an IPC chat plugin, I want the same, so that a slow or hung plugin never stalls the **Hub**.
29. As a user with a Slack, Matrix, Nextcloud Talk or plugin **Account**, I want its health to show as unknown until the first check answers, so that the badge never claims a state nobody checked.
30. As a user with such an **Account**, I want its **Conversation** list to show as loading until the first list arrives, so that an empty list never looks like no **Conversation**s.
31. As a user with such an **Account**, I want my send to go out before a pending list refresh, so that a slow refresh never delays my message.
32. As a user, I want the edit, delete, undo delete, reaction, GIF, card action and **ScheduledMessage** actions the **Hub** already has to run in the background too, so that the next wave can add their buttons without bringing a freeze back.
33. As a user, I want the **Hub** to stop sending a «stopped typing» signal after every message, so that each send costs one request, not two.
34. As a user, I want a failed action other than send to show the same chat notice as today, so that I still learn that it failed.
35. As a developer, I want one way to start a chat action and one way to take finished ones, so that a new action does not add another pair of methods to the **Provider** contract.
36. As a developer, I want Slack, Matrix, Nextcloud Talk and plugins to share one background wrapper, so that a new blocking **Provider** is off the UI side without new code.
37. As a developer, I want the guardrail script to fail when the **Hub** calls a blocking chat method directly, so that the click paths cannot slip back.
38. As a developer, I want `scripts/dev/frame-budget.sh` to show no gap over 100 ms while I send and open **Conversation**s on a live Teams Org **Account**, even with an expired token, so that I can prove the **Hub** stays responsive.

## Implementation Decisions

- **One rule, extended to clicks.** No chat action reaches the network on the UI side: not from a click, not from Enter, not from the tick. This is the existing rule in `CODING_STANDARDS.md`, applied to the paths both earlier specs left out.
- **One action pair on the `ChatProvider` contract (ADR-0038).** The **Hub** starts an action and gets a ticket; it takes the finished actions, each with its ticket and result, on a later tick or when woken. The action is a closed list: send text (plain, as a reply, as a mention), mark read, edit, delete, undo delete, add or remove a reaction, GIF, card action, create or cancel a **ScheduledMessage**, load older messages (added when the branch met `chat-actions-in-the-hub`). A send result carries the **Provider**'s server message id. The defaults answer «not started», and the **Hub** never falls back to a blocking call: a send that did not start shows as not sent, an open shows could not load, mark read is skipped, and any other action shows the unsupported notice.
- **History loads use the same shape.** Opening a **Conversation** or a **Channel** starts the background load of its latest messages through the existing background latest-messages pair, extended to every **Provider**. The **Hub** stops calling the synchronous stream open on a click. After an edit, delete or reaction, the reload of the open **Conversation** runs the same background load.
- **Teams implements the pair natively.** Teams Org and Teams Personal start each action on the tokio runtime they already hold and put the result into a finished-actions slot, as their history load does. Their existing background reads stay as they are. The Teams Org quote reply stops sending a fixed client message id and uses a fresh one, as the engine's own send does.
- **One Hub-side wrapper for blocking Providers (ADR-0038).** Slack, Matrix, Nextcloud Talk and IPC plugins keep their blocking methods. When the **Hub** attaches one of them, it wraps it in a background worker that owns the **Provider** for the life of the **Account**. The worker runs one call at a time from a queue. Actions go ahead of queued reads (list refresh, health, history); a running call is never interrupted. The wrapper answers the cheap reads the **Hub** makes on every tick (**Conversation** list, health, latest lines, list error) from its last result: unknown health and a loading list until the first result. It starts a list refresh and a health check where the **Hub** asks for a background inbox refresh, so the tick never reaches the server. Only a **Provider** that can be moved to another worker can be wrapped; the contract itself still does not require it.
- **Wake on result.** The worker and the Teams slots wake the **Hub** window when a result is ready, through the same channel that carries live Teams events. The **Hub** takes the result at once. The one-second tick still takes results, as a fallback.
- **PendingMessage.** A send creates a **PendingMessage** in the open **Conversation** at once, with a local id from a counter that only goes up and is never reused in the run. Its states are sending and not sent. The **Hub** sets no timeout of its own; the line stays sending until the **Provider** answers. On success the **Hub** replaces the **PendingMessage** with a line under the server message id. On failure it keeps the text and marks it not sent. Retry starts a new send with the same text; Discard removes the line. **PendingMessage**s live only in memory: one still sending at quit is never confirmed in the **Hub**, and one not sent is gone after a restart.
- **Order per Conversation.** Sends to one **Conversation** start in the order they were written and run one after another. A failed send does not stop the next one.
- **Matching the Provider's copy.** A live message whose server id matches a confirmed line updates it. A live message from the user that arrives before the send result, with an id the **Hub** does not know yet, is matched to the oldest sending **PendingMessage** in that **Conversation** with the same body, as today's rule does. That body match applies only while a **PendingMessage** is sending.
- **Late results.** A history result for a **Conversation** that is no longer open updates the **Hub**'s lines for it and leaves the screen alone. A mark-read result for a **Conversation** that is no longer open is applied silently. Results are matched by ticket and **Conversation**, never by «the last one».
- **Errors.** A failed send shows on its **PendingMessage**. A failed history load shows in the open **Conversation**, in place of the loading mark, with Retry. A failed mark read is logged and shows nothing. A failed edit, delete, reaction, GIF, card action or **ScheduledMessage** sets the chat notice as today.
- **Typing.** The **Hub** stops sending «stopped typing» after a send. Sending «typing» while the user writes stays out of scope.
- **The tick for blocking Providers.** The **Hub** no longer calls a Slack, Matrix, Nextcloud Talk or plugin health check or list fetch on the tick; it reads the wrapper.
- **Guardrail.** `scripts/check-agent-guardrails.sh` fails when the **HubController** or a `ui_*.rs` file calls a blocking chat method of a **Provider** directly (send, mark read, typing, edit, delete, undo delete, reaction, GIF, card action, **ScheduledMessage**, stream open, latest or older messages). The action dispatcher, the wrapper and tests are allowed. `CODING_STANDARDS.md` names the action pair and the wrapper as prior art.

## Testing Decisions

- A good test drives the **HubController** the way the shell does (Enter in the composer, a click on a **Conversation** or a **Channel**, the tick, a wake) and asserts what the user sees: the lines of the open **Conversation**, the sending and not-sent marks, the loading mark, the notice, the health badge, the list. It never asserts on private fields.
- **Hub seam with a holding fake Provider.** A fake `ChatProvider` implements the action pair and the background history load, counts calls to its blocking methods, and holds each started action until the test releases it with a result. Tests prove: Enter, opening a **Conversation**, opening a **Channel** and mark read return without any blocking method called; a **PendingMessage** shows at once and turns into the confirmed line or into not sent; Retry sends again and Discard removes it; three quick sends start in order and a failed first one does not stop the others; an early live copy and a late send result leave one line; a late history result for a closed **Conversation** does not repaint the open one; a failed history load shows Retry. Prior art: the counting fake in `chat_list_provider_reads.rs`, the background inbox refresh tests, `call_chat_history.rs`.
- **Wrapper seam.** A fake blocking `ChatProvider` behind the wrapper holds its calls on a barrier. Tests prove: the cheap reads answer from the last result without calling the fake, unknown and loading before the first; a send queued behind a list refresh runs before the next queued read; sends to one **Conversation** keep their order; a result wakes the **Hub**. Prior art: the holding fakes of [network-off-the-hub-tick](../network-off-the-hub-tick/spec.md).
- **Provider seam for Teams Org and Personal.** Against the recorded chatsvc fixtures, a started send returns the server message id from the post answer as its result, and the quote reply sends a fresh client message id.
- **Guardrail seam.** The guardrail script fails on a planted direct call in a controller file and passes on the dispatcher.
- **Acceptance.** With a live Teams Org **Account**, `scripts/dev/frame-budget.sh` reports no gap over 100 ms while the owner sends five quick messages and opens five **Conversation**s; a second run does the same with an expired token. Both need a real **Session**, so they run by hand, not in CI.

## Out of Scope

- Buttons for edit, delete, reaction, reply, mention, GIF, card action, **ScheduledMessage** and loading older messages. Wave 5 of the audit (`chat-actions-in-the-hub`) adds them on top of this action pair.
- Sending «typing» while the user writes.
- Keeping **PendingMessage**s across a restart.
- Clearing up the single chat notice that many places write (audit A28).
- Stage mute and leave, `pw-dump`, desktop notifications, IMAP timeouts, synchronous config writes and the avatar cache read in drawing. They go to a later spec, `network-off-the-hub-edges` (audit wave 2b).
- Stale guards for calendar and news sync, **Account** id reuse, memory caps, the diagnostics bridge and the onboarding double click. They go to a later spec, `hub-state-hygiene` (audit wave 2b).
- Making `ChatProvider` `Send` or `Sync`.

## Further Notes

- The Teams engine already answers a message post with the new message id, and a live message event carries the same id. No client message id has to travel back.
- The Teams Org realtime path today matches a sent line to its live copy by exact body against a line whose id starts with `local-`. Other **Provider**s have no match and show the local line beside the **Provider**'s copy after a reopen.
- Slack and Nextcloud Talk use a blocking HTTP client and Matrix owns its own tokio runtime. Both break inside an async task, so the wrapper's worker is a plain OS worker, not a tokio task.
