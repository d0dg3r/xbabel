# Feature Spec: Mentions and Replies on Today

**Status:** ready-for-agent

## Problem Statement

[Today Loop](../today-loop/spec.md) lists a Group, **MeetingChat** or **Channel** on **Today** only when its **Provider** reports a mention or a reply to the user. No **Provider** reports that yet. In production **Today** therefore shows unread Direct **Conversation**s only, and a question to the user in a Group stays hidden on the browse list.

## Solution

Each **Provider** that knows it reports which unread rows hold a mention or a reply to the user. The **Hub** fills the flag that Today Loop ticket 02 keeps for fixtures. Teams Org comes first: the in-tree engine already reads the activity feed of Teams (`chatsvc::ActivityFeed`), and our **Provider** does not use it.

## Tickets

- [01: Teams Org reports mentions and replies](issues/01-teams-org.md) (`ready-for-agent`), after Today Loop 02
- [02: Teams Personal reports mentions and replies](issues/02-teams-personal.md) (`ready-for-agent`), after 01
- [03: Matrix and Nextcloud Talk report mentions](issues/03-matrix-and-talk.md) (`ready-for-agent`), after 01
- [04: Slack and plugins: what can they report?](issues/04-slack-and-plugins.md) (`needs-info`), after 01

## User Stories

1. As a Teams user, I want a Group, **MeetingChat** or **Channel** where somebody mentioned me on **Today**, so that I see the question without opening the lists.
2. As a Teams user, I want a **Channel** post of mine that got a reply on **Today**, so that I can answer.
3. As a user, I want a mention of everybody to stay off **Today**, so that a noisy room does not bury the day.
4. As a user, I want the row gone from **Today** once I have read it, here or on another device.
5. As a user, I want **Today** to keep working when the feed cannot be read, so that a fault there costs only these rows.

## Implementation Decisions

- **What counts:** a mention of the user as a person or through a tag, and a reply to the user. A mention of a whole **Channel**, team or everybody does not count, nor does a reaction.
- **The flag needs both:** the activity is unread, and the row itself still has unread messages. Today Loop decides the second half.
- **Own mapping of activity types.** `chatsvc::activity_mentions` knows only `mention` and `mentionInCommunity`. A Group uses `mentionInChat`, a reply `reply` or `replyToReply`. The mapping lives in `xbabel-teams`, not in the engine.
- **Contract:** `ChatProvider` gets one method with a default that reports nothing, so other **Provider**s stay correct unchanged.
- **Network work stays off the UI side.** The feed is read together with the list refresh, in the background, and at most once per refresh.
- **Reading a row does not write to the feed.** Marking the activity read in Teams is a later decision.
- The `@word` scan stays out of **Today** ([ADR-0043](../../adr/0043-today-is-the-hub-loop.md)).
- No activity text goes to the log or to SQLite.

## Testing Decisions

- **Provider seam:** recorded feed pages with made-up people, through a fake transport.
- **Hub seam:** `HubController` with a **Provider** fixture that already stores the value, not the fixture setter of Today Loop.

## Out of Scope

- An activity surface of its own, reactions, missed **Call**s.
- Replacing the Mentions tab on the browse lists.
- Desktop notices for mentions.
