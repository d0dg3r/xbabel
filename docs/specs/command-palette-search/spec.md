# Feature Spec: Command Palette Search

**Status:** ready-for-agent

## Problem Statement

`Ctrl+K` opens the **Command Palette** from any section, but a typed query only finds **UnifiedEvent**s and seven commands. Reaching a **Conversation**, a **Channel**, or a **Person** means leaving the keyboard and scanning a list. The palette is already where jump and command live. It does not yet know the people and chats the **Hub** has cached.

## Solution

The same **Command Palette** keeps its commands and its **UnifiedEvent** search, and also finds cached **Conversation**s, Teams Org **Channel**s, and **Person**s. A hit opens the row the list would open. The search reads the cache already on hand. It does not call a **Provider**, and it does not search message text.

## User Stories

### The palette that already exists

1. As a user, I want `Ctrl+K` to open the **Command Palette** from any section and focus the input, so that jump stays one shortcut.
2. As a user, I want `Ctrl+K` while the palette is open to close it, so that the shortcut still toggles.
3. As a user, I want Esc, the backdrop, and the top-bar control to close the palette, so that leaving it stays where it is.
4. As a user, I want the arrow keys to move the selection, including wrapping at the ends, and Enter or a click to run that row, so that the keyboard path is unchanged.
5. As a user, I want an empty input, including one that is only spaces, to show the seven commands and then up to six upcoming **UnifiedEvent**s, so that opening the palette does not dump every chat.
6. As a user, I want those seven commands to keep their current labels, keyword match, and effects, so that New Event, Join Next Meeting, Sync, Today, and the three **Context** switches do not move.
7. As a user, I want those commands to stay available in every **Context**, so that I can still switch **Context** from the palette.
8. As a user, I want **UnifiedEvent** search to keep its current offline match, **Context** filter, cap of 12, and ordering, so that calendar jump does not change.
9. As a user, I want choosing a **UnifiedEvent** to keep jumping to the calendar and selecting it, so that the old path stays.
10. As a user, I want a **UnifiedEvent** that is no longer visible to keep its current message, so that this feature does not rewrite calendar errors.
11. As a user, I want a command that cannot run, such as Join Next Meeting with nothing to join, to keep its current message, so that command failures stay as they are.

### What a typed query adds

12. As a user, I want a typed query to add cached **Conversation**s, Teams Org **Channel**s, and **Person**s after the **UnifiedEvent**s, so that I can jump to them from the same palette.
13. As a user, I want Direct, Group, bot, and **MeetingChat** **Conversation**s included, so that every **Conversation** the lists already keep is reachable.
14. As a user, I want a **Channel** included only when it is a Teams Org **Channel** already in the cache, so that a Slack channel is not pretended to be a **Channel**.
15. As a user, I want a **Person** included from the merged cache, so that the palette finds the same people as **Personen** before any directory lookup.
16. As a user, I want **MailMessage**, **DirectoryPerson**, **NewsItem**, and **DraftProposal** left out, so that the palette does not become an inbox, a live directory, a news search, or a draft list.
17. As a user, I want each keystroke to search only what is already cached, so that typing does not call a **Provider**.

### Who is eligible

18. As a user, I want the active **Context** to hide **UnifiedEvent**s, **Conversation**s, **Channel**s, and **Person**s that do not belong to it, so that Work does not show Personal.
19. As a user, I want a **Channel** to take the **Context** of its **Account**, so that a **Channel** follows the same filter as its list.
20. As a user, I want a **Person** to use the same **Context** rule as the **Personen** list, so that someone who belongs to Work and Personal still appears in each of those and under All.
21. As a user, I want a hidden **Conversation** left out and a muted **Conversation** kept, so that the palette does not reveal what the chat list hides.
22. As a user, I want the palette to ignore the list triage Alle, Ungelesen, and @Erwähnt, so that a read chat is still findable while the list shows unread.
23. As a user, I want the palette to ignore the text filter typed into Chats, Gruppen, Kanäle, or **Personen**, so that a list filter does not silently shrink `Ctrl+K`.
24. As a user, I want a cached row the destination list would show, once triage and that list's own text filter are set aside, to be eligible, so that the palette and the list agree on who exists.

### How a query matches

25. As a user, I want the match to use the **Conversation** title, the Direct participant email, the **Channel** title, and a **Person**'s name, every email, and every phone, so that I find the identity I already see.
26. As a user, I want the latest line and older messages left out of the match, so that this is a jump to a row and not a message search.
27. As a user, I want the query split on whitespace, with punctuation staying on its word, so that `anna,` does not count as `anna`.
28. As a user, I want a hit when every word occurs in some identity field, ignoring capitals and without folding umlauts, so that `Meier Anna` finds `Anna Meier` and `Muller` does not find `Müller`.
29. As a user, I want one character to be enough, so that a short name is not blocked by a minimum length.
30. As a user, I want the rank of a hit to be the best single field against the whole query: equal, then starting with the query, then containing it, so that `anna meier` on the name `Anna Meier` ranks as equal.
31. As a user, I want `Meier Anna` on `Anna Meier` to match as contains, not as equal and not as a prefix, so that word order changes rank and not eligibility.
32. As a user, I want `meier firma` to match a **Person** whose name holds one word and whose email holds the other, so that a name and a company can be typed together.
33. As a user, I want a phone to match only the stored form, so that `079` does not match `+4179…`.
34. As a user, I want commands to keep matching by their current keyword text, so that the new word rule does not change command lookup.
35. As a user, I want **UnifiedEvent**s to keep matching by their current search, so that calendar lookup does not switch to the new word rule.

### Order and caps

36. As a user, I want a typed query to list **UnifiedEvent**s, then **Conversation**s, then **Channel**s, then **Person**s, then matching commands, so that calendar hits stay in front.
37. As a user, I want at most 12 **UnifiedEvent**s and at most 8 of each new kind, so that one long list cannot push the others off.
38. As a user, I want an empty kind omitted, so that a query with no **Channel** does not leave a hole.
39. As a user, I want the same rank to keep **Conversation**s in chat-list order (pinned, then latest activity, then title), **Channel**s by title, and **Person**s by name then email, so that the cap of 8 shows the rows the list would put first.
40. As a user, I want **UnifiedEvent**s of the same rank to keep their current order by start time, so that calendar ordering stays.
41. As a user, I want a Direct **Conversation** and a **Person** who share an email to stay two rows, with the **Conversation** first, so that chat and the person card remain different destinations.
42. As a user, I want two **Conversation**s with the same title on two **Account**s to stay two rows, so that I can pick the right **Account**.

### What a row shows

43. As a user, I want the row title to be the name the list already shows, so that the palette and the list name the same thing.
44. As a user, I want a Direct row's second line to be the participant email and the **Account**'s **Hub** label, or only that label when no email is known, so that two Directs stay distinct.
45. As a user, I want a Group, a bot, a **MeetingChat**, and a **Channel** to show only the **Account**'s **Hub** label on the second line, so that the **Account** tells them apart.
46. As a user, I want a **Person** row to show every email, or the phone numbers when there is no email, so that it matches the **Personen** row.
47. As a user, I want the badge to read Chat, Bot, Gruppe, Meeting-Chat, Kanal, or Person in German, and Chat, Bot, Group, Meeting chat, Channel, or Person in English, so that the kind is visible in the active **InterfaceLanguage**.
48. As a user, I want no unread count and no latest line on the row, so that the row does not look like a message hit.
49. As a user, I want switching **InterfaceLanguage** to update the placeholder, the empty sentence, the badges, and the failure sentence immediately, so that the palette follows the **Hub** language.

### Choosing a hit

50. As a user, I want a successful Direct or bot to open that **Conversation** in Chats, so that I land where that row lives.
51. As a user, I want a successful Group or **MeetingChat** to open in Gruppen, so that groups stay in their section.
52. As a user, I want a successful **Channel** to open in Kanäle, so that I land in that **Channel**.
53. As a user, I want opening a **Conversation** or a **Channel** to mark it read, so that the palette does what a list click already does.
54. As a user, I want a successful **Person** to open the existing person card, including the mail history that card already shows, so that I do not get a second card.
55. As a user, I want choosing a hit not to place a **Call**, send a message, or start composing, so that jump is not an action on the **Provider** beyond opening the row.
56. As a user, I want an active **Call** to keep running, so that changing section does not hang up.
57. As a user, I want the palette to close after a choice, so that the destination is what I see next.
58. As a user, I want a successful open to clear only the destination section's text filter, so that the chosen row is visible there.
59. As a user, I want a successful open of Chats or Gruppen to set that section's triage to Alle, so that an unread-only list does not hide the row I just opened.
60. As a user, I want a successful **Person** open to clear the **Personen** search text, so that the cached row is listed and the live **DirectoryPerson** hits of that search go away.
61. As a user, I want the other sections to keep their text filters and triage, so that opening a chat does not wipe the **Personen** search.
62. As a user, I want leaving **Today** by this jump to clear the **Today** selection the same way any other exit does, so that the landing rule stays one rule.

### When the choice fails

63. As a user, I want a hit that is no longer visible to leave me in the current section, leave every list filter alone, close the palette, and say «Der Eintrag ist in diesem Kontext nicht mehr sichtbar.» or "That entry is no longer visible in this context.", so that a stale row does not navigate.
64. As a user, I want an open that fails because the **Session** is not ready or the **Provider** is missing to leave me in the current section, leave every list filter alone, close the palette, and show the message that failure already uses, so that a failed open does not drop me into an empty list.

### Empty and prompt copy

65. As a user, I want the prompt to read «Chats, Kanäle, Personen, Termine oder Befehl…» or "Chats, channels, people, events, or a command…", so that the field names what I can type.
66. As a user, I want no matches to read «Nichts Passendes im Cache für diesen Kontext.» or "Nothing matching in the cache for this context.", so that the empty state covers more than events and commands.

## Implementation Decisions

- Extend the **Hub** command-palette search and the **Hub** command-palette execute. Do not add a second search surface.
- New hits come from the **Conversation**, **Channel**, and **Person** caches the lists already hold. Match them in memory. Do not add a message index, and do not move **UnifiedEvent** search off its current offline search.
- The seven commands stay on their current keyword catalog.
- A palette row carries the localized title, second line, and badge. The shell paints those fields and does not match on its own.
- Eligibility for a **Conversation** is the set the chat list would show for that kind after the active **Context** and the hidden flag, with triage and the section text filter ignored. A **Channel** uses the **Channel** list the same way. A **Person** uses the **Personen** **Context** rule.
- Rank is computed per hit from the best identity field against the full trimmed query. Exact beats prefix beats substring. Tie-breaks are the list orders named in the stories. Caps apply after that sort. Commands stay last and are not capped by the new limits.
- Execute tries the open first. Only a successful open changes section, clears the destination text filter, sets Chats or Gruppen triage to Alle, or clears the **Personen** search. The palette then closes.
- A **Conversation** or **Channel** open is the same open the list click uses, including mark-read. A **Person** open is the same card open **Personen** already uses.
- The **Account** label on a row is the **Hub** label the lists already show.
- Failure to open uses the existing error text. A hit that is no longer in the eligible set uses the new not-visible sentence. **UnifiedEvent** and command failures keep their current sentences.
- Placeholder, empty sentence, badges, and the not-visible sentence come from the **InterfaceLanguage** catalog. German uses Swiss spelling.

## Testing Decisions

- A good test drives the **Hub** command palette from the outside: query in, rows and effects out. It does not assert a private index or a scan helper.
- One seam: the **Hub** controller's palette search and palette execute, in the style of the existing command-palette tests. Search tests cover eligibility, match, rank, caps, order, and row text. Execute tests cover the destination section, the opened row, mark-read, the cleared destination filter, triage Alle, the cleared **Personen** search, and the two failure outcomes that leave the section and the filters untouched.
- The shell test is only that the palette renders the title, second line, and badge the controller returned, plus the placeholder and the empty sentence. It does not re-implement matching.
- Prior art is the existing command-palette controller tests and the **Personen** list tests for **Context** and row identity.

## Out of Scope

- Message text, latest-line search, and a full-text index of messages.
- **MailMessage**, **DirectoryPerson**, **NewsItem**, and **DraftProposal** hits.
- A live **Provider** query while typing.
- National phone formats, umlaut folding, and punctuation stripping.
- Slack, Matrix, or Talk spaces treated as a **Channel**.
- Placing a **Call**, sending, or composing from a palette hit.
- Changing **UnifiedEvent** search, command keywords, or the `Ctrl+K` toggle.
- A second search field.

## Further Notes

Earlier specs kept the **Command Palette** on **UnifiedEvent**s so that chat, people, and mail work would not widen it in passing. This spec is that later widening. Those specs stay as they were. The glossary term is **Command Palette**. «Globale Suche» is not a second concept.

## Tickets

- [01: Conversation hits open](issues/01-conversation-hits-open.md)
- [02: Channel hits open](issues/02-channel-hits-open.md)
- [03: Person hits open](issues/03-person-hits-open.md)
