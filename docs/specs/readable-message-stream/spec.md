# Feature Spec: Readable Message Stream

**Status:** ready-for-agent

Follows [slack-readable-inbox](../slack-readable-inbox/spec.md). The Slack **Provider** stays [ADR-0011](../../adr/0011-slack-chat-provider.md).

## Tickets

- [01: Slack text reads as text](issues/01-slack-text-reads-as-text.md) (`ready-for-agent`)
- [02: Time and five-minute groups for Teams and Slack](issues/02-time-and-groups-teams-slack.md) (`ready-for-agent`)
- [03: Day dividers](issues/03-day-dividers.md) (`ready-for-agent`)
- [04: Matrix and Talk senders, own lines, and time](issues/04-matrix-talk-senders-and-time.md) (`ready-for-agent`)
- [05: Teams line breaks and link addresses](issues/05-teams-line-breaks-and-link-addresses.md) (`ready-for-agent`)
- [06: Clickable links on every Provider](issues/06-clickable-links.md) (`ready-for-agent`)
- [07: Owner visual check](issues/07-owner-visual-check.md) (`ready-for-human`)

Ticket 01 can start now. Every other ticket waits for PR #87 ([network-off-the-chat-mutations](https://github.com/d0dg3r/xbabel/pull/87)) merged into `main`.

## Problem Statement

An open **Conversation** is hard to read. A Slack line shows raw markup: `<@U123>` instead of a name, `<https://…|label>` instead of a link, `&amp;` instead of «&». No line of any **Provider** carries a time, so the user cannot tell this morning from last week. Teams messages with several paragraphs collapse into one line, and a Teams link with its own label loses its address. Matrix and Nextcloud Talk lines have no sender and never count as the user's own. No link can be clicked.

## Solution

The stream shows names, link labels, and plain characters. The time stands beside the sender; a grouped message shows it on hover. A pause of more than five minutes starts a new group. A divider separates days: «Heute», «Gestern», then the date. Matrix and Talk lines name their sender and mark the user's own lines with «Du». Teams paragraphs keep their line breaks. Web links open in the browser on every **Provider**. Bold, italic, and strike-through marks stay as typed.

## User Stories

1. As a user, I want a Slack mention to show the **Participant**'s name, so that I know who is addressed.
2. As a user, I want a Slack mention with an unknown user to fall back to the label Slack sends, then to the user id, so that the words around it still make sense.
3. As a user, I want Slack channel, group, and broadcast mentions as `#name`, `@group`, `@here`, `@channel`, and `@everyone`, so that no angle-bracket markup is left.
4. As a user, I want a labelled Slack link to show its label, so that I read words and not markup.
5. As a user, I want `&amp;`, `&lt;`, and `&gt;` shown as «&», «<», and «>», also inside a **CodeBlock**, so that text and code read as written.
6. As a user, I want the Slack latest line in the list cleaned the same way, so that the list and the stream agree.
7. As a user, I want the time beside the sender in my local zone, so that I know when a message was written.
8. As a user, I want the time of a grouped message on hover, so that the stream stays calm.
9. As a user, I want a new group after a pause of more than five minutes, so that a later message shows its own time.
10. As a user, I want a divider between days, so that I see where a day starts.
11. As a user, I want «Heute» and «Gestern» on the newest dividers and a date on older ones, so that I need no arithmetic.
12. As a user, I want the dividers to move on at midnight, so that yesterday's messages do not stay under «Heute».
13. As a user, I want a message without a time to show none, so that the **Hub** never invents one.
14. As a Matrix or Talk user, I want each line to name its sender, so that a Group is readable.
15. As a Matrix or Talk user, I want my own lines shown as «Du», so that I can tell them apart.
16. As a Teams user, I want paragraphs, lists, and line breaks kept, so that a structured message stays structured.
17. As a Teams user, I want a labelled link to keep its address, so that I can follow it.
18. As a user, I want to click a web link in any stream, so that it opens in my browser.
19. As a user, I want links other than `http` and `https` not to open, so that a message cannot start a program.
20. As a user, I want a click on a link not to select the message, so that one click does one thing.
21. As a user, I want the stream to stay smooth, so that times and links cost no visible delay.

## Implementation Decisions

- A chat line gains an optional sent time in epoch seconds. The **Provider** sets it from the time the service stores: Teams message time, Slack `ts`, Matrix origin server time, Talk `timestamp`. IPC plugins keep their protocol and send none.
- The prepared stream owns time labels, grouping, and dividers. The shell passes the current time and zone in; the controller reads no wall clock.
- Grouping keeps today's sender rule and adds two breaks: more than five minutes since the previous message, or a new local day. A line without a time follows the sender rule only and never creates a divider.
- Times follow the clock format the **Hub** already uses. Dividers are in the active **InterfaceLanguage**.
- Slack markup is decoded in the Slack **Provider**, brackets first and entities second, so that a typed `&lt;` never turns into markup. Names come from the name cache that already exists; decoding makes no extra request per message.
- Until ticket 06, a labelled link shows «label (address)» in the stream, so that no address is lost. The latest line in the list shows the label only.
- Ticket 06 gives a chat line its link targets beside the plain text. The body stays plain text; there is no formatted-text model.
- Bare `http` and `https` addresses in the text are found when the stream is prepared, not while painting.
- Links open through the existing opener, which accepts only web links.
- Teams text keeps line breaks from paragraphs, breaks, and list items. The shared HTML helper of the calendar stays unchanged.
- Matrix and Talk set sender id, sender name, and own lines. A missing name falls back to the id.
- No glossary change. No new ADR.

## Testing Decisions

A good test checks what the user sees or what a **Provider** returns, not helper functions or pixels.

1. **Hub seam:** `HubController` with test **Provider**s and a fixed time and zone. Covers names, time labels, groups, dividers, midnight, own lines, and link targets. Visible controls also need a test of the shell source, as in the existing stream tests.
2. **Provider seam:** recorded answers per **Provider** crate. Covers markup, time, sender, own lines, line breaks, and link addresses.

Prior art: the Slack history mapping tests, the stream tests, and the Matrix and Talk **Provider** tests. The look is the owner's check, not a CI gate.

## Out of Scope

- Bold, italic, strike-through, and quote formatting.
- Link previews.
- Talk placeholders for mentions and files.
- A time field in the IPC plugin protocol.
- The chat panel inside a **Call**.
- Slack replies, reactions, edit, and delete: see [slack-message-actions](../slack-message-actions/spec.md) for the last three.

## Further Notes

- The idea for day dividers and hover times came from looking at the `rust-slack` demo. No code is taken: it talks to Stream, not to Slack, and has no license file.
- PR #87 changes the same stream files and conflicts with `main`. Its branch also predates the message actions of [chat-actions-in-the-hub](../chat-actions-in-the-hub/spec.md), so it must be brought up to date first.
