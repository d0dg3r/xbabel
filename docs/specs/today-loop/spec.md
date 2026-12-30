# Feature Spec: Today Loop

**Status:** ready-for-agent

## Problem Statement

Opening the **Hub** still starts the day in a messenger shell: icon rail, then Chats, Groups, or Channels. **Today** shows a capped unread column, and a click on a row jumps into that messenger section. A Group, **MeetingChat**, or **Channel** that needs a reply is not on **Today**. The user cannot see what matters, join or reply, and return without first choosing a browse list.

## Solution

A fresh start opens **Today**. The first glance is the live **Call** or **MeetingStage**, the next joinable **UnifiedEvent**, the local day's agenda as a film, and one scrollable list of rows that need a reply: every unread Direct **Conversation**, and a Group, **MeetingChat**, or **Channel** only when its **Provider** reports a mention or a reply to the user. Opening a row marks it read and opens a focused stream with the composer; a compact **Today** companion stays beside that stream. The nine-icon rail does not remain. Browse lists stay the second step, reached from the title-bar overflow and the **Command Palette**. Layout is [ADR-0044](../../adr/0044-today-loop-layout-is-companion.md). The loop is [ADR-0043](../../adr/0043-today-is-the-hub-loop.md). Prototype `spikes/today-loop` variant **C Begleiter** won.

Until a **Provider** fills a mention or reply flag, that Group, **MeetingChat**, or **Channel** stays off **Today**. Fetching those flags is a later spec. The current `@word` scan of the latest line does not count.

## User Stories

### Launch and return

1. As a user, I want a fresh **Hub** start to open **Today**, so that the day is the first surface.
2. As a user, I want a stored launch section other than **Today** to be ignored on a fresh start, so that Settings cannot restore the messenger shell as the way the day starts.
3. As a user, I want tray restore to show the surface that was hidden, so that putting the window away does not force **Today**.
4. As a user, I want a **Context** switch not to force **Today**, so that changing All, Work, or Personal keeps the open surface.
5. As a user, I want a visible **Today** target in the title bar, so that I can return without a rail.
6. As a user, I want shortcut `1` to open **Today**, so that the keyboard path matches the visible target.
7. As a user, I want the palette command for **Today** to open **Today**, so that `Ctrl+K` can return as well.
8. As a user, I want Esc from a stream opened on **Today** to return to **Today**, so that the loop closes in one step.
9. As a user, I want Esc from a stream opened on a browse list to return to that list first, so that browse work is not dumped onto **Today**.
10. As a user, I want Esc to leave the **Command Palette** alone while it is open, so that the palette still closes first.

### First glance

11. As a user, I want the first glance to show a live **Call** or **MeetingStage**, the next joinable **UnifiedEvent**, the day's agenda, and the reply-needed rows, so that I can see what applies now.
12. As a user, I want the interrupt band to keep the existing slot priority: **Call**, else **MeetingStage**, else today's next joinable **UnifiedEvent**, else empty, so that the most urgent session stays first.
13. As a user, I want a live **Call** or **MeetingStage** to stay on the interrupt band when its **Account** is outside the active **Context**, so that Leave and call actions remain reachable.
14. As a user, I want Join from the interrupt band to keep me on **Today**, so that joining does not open Calendar.
15. As a user, I want the agenda to list every **UnifiedEvent** of the local calendar day as a film, so that the day reads as a whole under the interrupt.
16. As a user, I want all-day **UnifiedEvent**s first, then timed ones by start, with the same start ordered by title, so that the film is stable.
17. As a user, I want past **UnifiedEvent**s to remain on the film, so that I can still open them.
18. As a user, I want an empty agenda film to stay visible and say the day is free, so that the region does not collapse.
19. As a user, I want the reply-needed list to be one list, ordered by last activity, so that the newest need is first.
20. As a user, I want that list to scroll with no cap of five and no jump to Chats, so that a sixth row does not force the messenger section.
21. As a user, I want each reply-needed row to show title, Direct / Group / **MeetingChat** / **Channel** mark, **Account**, **Context**, and latest line, so that I know where a reply would go.
22. As a user, I want every unread Direct **Conversation** on that list, so that a 1:1 is not waiting on a mention flag.
23. As a user, I want a Group, **MeetingChat**, or **Channel** on that list only when its **Provider** reports a mention or a reply to the user, so that a noisy room does not bury the day.
24. As a user, I want a Group, **MeetingChat**, or **Channel** with unread and no such **Provider** report to stay off **Today**, so that unread without a mention remains a browse-list count.
25. As a user, I want an `@word` in the latest line not to count as a mention, so that the old triage scan cannot put a row on **Today**.
26. As a user, I want the reply-needed list to follow the active **Context**, so that Work hides Personal rows.
27. As a user, I want an empty reply-needed list to stay visible and say nothing needs a reply, so that the region does not collapse.
28. As a user, I want People to stay off the first glance, so that **Today** is not a directory.
29. As a user, I want News and Quick Links to stay on **Today** below the first glance, so that the briefing remains reachable.
30. As a user, I want a **DraftProposal** to appear as a compact line on **Today**, so that a draft is visible without a full drafts board.
31. As a user, I want opening that draft line to open the same focused stream with the composer prefilled, so that Accept stays human.
32. As a user, I want `+ Event` on **Today** to open the same editor as Calendar, so that **Today** grows no editor of its own.

### Agenda inspector

33. As a user, I want a click on an agenda film item to select that **UnifiedEvent** and show the existing inspector on **Today**, so that details, RSVP, and Join stay one click away.
34. As a user, I want the reply-needed list to stay put while that inspector is open, so that replies do not disappear behind the event.
35. As a user, I want «Back to agenda» and Esc to clear the event selection and show the film again, so that I can leave the inspector without changing section.
36. As a user, I want Join from that inspector to keep me on **Today**, so that joining does not open Calendar.
37. As a user, I want leaving **Today** or a **Context** change that hides the selected **UnifiedEvent** to clear the selection, so that the inspector cannot show a hidden event.

### Focused stream and companion

38. As a user, I want a click on a reply-needed row to mark it read, so that opening is reading.
39. As a user, I want that click to open a focused stream with the composer, so that the reply does not happen inside the **Today** list.
40. As a user, I want the composer to name the **Account** and **Provider** («Antworten als»), so that I do not reply from the wrong identity.
41. As a user, I want the browse list not to sit beside a stream opened from **Today**, so that the messenger shell is not the reply surface.
42. As a user, I want a compact **Today** companion beside that stream, showing the interrupt and the remaining reply-needed rows, so that the rest of the day stays visible.
43. As a user, I want the companion to be remaining **Today** work, not a Chats, Groups, or Channels list, so that the companion does not recreate the rail.
44. As a user, I want a click on another companion reply row to open that stream, so that I can take the next reply without a full return.
45. As a user, I want a row that no longer needs a reply to leave **Today** and the companion, so that the list stays a glance.
46. As a user, I want the stream inspector to stay closed until I ask (`Ctrl+.`), so that the stream stays focused.
47. As a user, I want after a send the stream to stay open, so that a reply does not bounce me away.
48. As a user, I want returning to **Today** to be one step from that stream, so that the loop closes.

### Browse without a rail

49. As a user, I want the nine-icon rail gone, so that the day does not start on messenger chrome.
50. As a user, I want Calendar, Chats, Groups, Channels, People, Calls, Drafts, and Settings reachable from a title-bar overflow, so that every browse job remains one step away.
51. As a user, I want those same jobs reachable from the **Command Palette**, so that the keyboard path does not depend on a rail.
52. As a user, I want shortcuts `2`–`9` to keep opening those browse jobs, so that dropping the rail does not drop the keys.
53. As a user, I want those shortcuts ignored while a text input is focused, so that typing a digit does not leave the composer.
54. As a user, I want Chats, Groups, and Channels to stay three browse lists, so that a Direct, a Group, and a **Channel** remain different work.
55. As a user, I want a browse list to keep its own remembered **Conversation** or **Channel**, filter, and triage, so that the second step still works as it does today.
56. As a user, I want opening a row on a browse list to keep that list beside the stream, so that browse work stays a list-and-stream surface.
57. As a user, I want Calls browse to stay for history, dial, and SpeedDial, so that **Today** does not become the call log.
58. As a user, I want the **Context** filter to stay visible in the title bar, so that All, Work, and Personal remain one step away.
59. As a user, I want **Context** to stay one step away on every surface, so that dropping the rail does not hide the filter.

### Calls and notices

60. As a user, I want an incoming **Call** to appear as a banner over the open surface, so that a ring does not replace the stream I am in.
61. As a user, I want hangup or reject to return to that same surface, so that the interrupt does not steal the loop.
62. As a user, I want hangup to open **Today** only when nothing else was open, so that a fresh idle **Hub** still lands on the day.
63. As a user, I want a desktop chat notice click to open the same focused stream as the **Today** row, so that a notice does not dump me into Chats.
64. As a user, I want a reminder notice click to open **Today** and that **UnifiedEvent**, so that a meeting reminder lands on the day.
65. As a user, I want a **Call** notice not to change section, so that a ring stays a banner.
66. As a user, I want **QuietHours** to stay as they are, so that this loop does not change notice policy.
67. As a user, I want palette «Join next meeting» to keep its current behaviour, so that it can still join a later day and switch to Calendar.

### Kept Today rules

68. As a user, I want the slot to stay empty after today's last joinable **UnifiedEvent**, so that **Today** does not peek ahead.
69. As a user, I want an in-progress **UnifiedEvent** to beat a later one on the interrupt band, so that the meeting I am already in wins.
70. As a user, I want all-day **UnifiedEvent**s and **UnifiedEvent**s without a join target to stay out of the interrupt band, so that the band is only for something I can enter.
71. As a user, I want a **Call** to take the interrupt band ahead of an open **MeetingStage**, with the **MeetingStage** kept as a second line that still offers Leave, so that an incoming call does not hide the meeting.
72. As a user, I want no second 5-minute reminder banner on **Today**, so that the interrupt band is that reminder.
73. As a user, I want the reminder banner to keep appearing on browse surfaces, so that those surfaces do not lose it.
74. As a user, I want agenda and interrupt to follow the local date while the window stays open past midnight, so that the new day appears without a restart.

## Implementation Decisions

- **ADR-0043**, **ADR-0044**, and glossary term **Today**. Prototype `spikes/today-loop` variant C is the layout; A and B are not built.
- **One behaviour module, the Hub controller.** It exposes the **Today** loop model: interrupt band, local-day agenda film, reply-needed rows, selected **UnifiedEvent**, focused stream origin (Today or browse), companion visibility, and the surface a **Call** banner sits over. The GPUI shell renders that model. It does not decide membership, sort order, or where Esc returns.
- **Supersedes** the done Today specs' unread column of five, title order, click that opens Chats, two-column Spalten layout, and icon-rail navigation. Slot priority, local day, agenda inspector, `+ Event`, News, Quick Links, and palette «Join next meeting» stay unless this spec says otherwise.
- **Fresh start** always opens **Today**. A stored launch section is ignored for that start. Settings may keep or drop the launch-section control; the next start is still **Today**. Tray restore shows the surface that was hidden.
- **Reply-needed membership:** Direct with `unread_count > 0`; Group, **MeetingChat**, or **Channel** only when a **Provider** mention or reply-to-the-user flag is true and unread remains. Missing flags mean the row stays off **Today**. The `@word` scan is not that flag. This spec does not add **Provider** fetches for those flags. The Hub may hold the flags on the list-row types with default false, so a later **Provider** spec can fill them.
- **Order** is last activity, newest first. The Hub already reads activity for list windows; rows without a timestamp sort after those with one, then by title.
- **Open from Today** marks the row read through the existing mark-read path, opens the existing stream and composer, keeps the section on the Today loop (companion + stream), and does not switch to Chats, Groups, or Channels.
- **Open from a browse list** keeps that list beside the stream. Esc returns to that list first.
- **Companion** shows the interrupt band and remaining reply-needed rows. It is not a browse list.
- **Rail** is not painted. Title-bar **Today** target, overflow for the other eight jobs, **Context** filter, and **Command Palette** remain. Shortcuts `1`–`9` stay.
- **Call banner** overlays the open surface. Hangup returns there. **Today** only if nothing else was open.
- **Desktop chat notice** opens the same focused stream as the **Today** row. A reminder notice opens **Today** and that **UnifiedEvent**. A **Call** notice does not change section.
- **Inspector** on a focused stream stays closed until `Ctrl+.`. Agenda click still opens the event inspector on **Today**.
- **No mail client.** No **MeetingStage** restyle. No light theme. No new secrets.

Prototype state that the Hub model should be able to express (from `spikes/today-loop`):

```
surface: today | stream | browse
streamFrom: today | browse
companion: only when surface=stream and streamFrom=today
replyNeeded(row):
  Direct -> unread
  Group | MeetingChat | Channel -> unread AND providerMentionOrReply
```

## Testing Decisions

A good test asserts what the Hub controller returns and how section, selection, stream origin, companion, join, and the **Call** banner change. It does not render GPUI as the behaviour seam, treat an `@word` as a mention, or launch Chromium.

**Primary seam: the Hub controller**, exercised with fakes and a fixed `now`, the same way existing **Today**, visible **Conversation**s, palette commands, RSVP, and meeting join are already tested.

**Second seam: the GPUI shell**, only for stories that name a visible control (no rail, title-bar **Today** target, overflow, companion beside the stream, notice click). Those tests drive the shell that calls the controller. A headless controller test alone does not close a visible-control story.

Cover at least: fresh start on **Today**; ignored stored launch section; tray restore of the hidden surface; reply-needed membership including Direct unread, Group without a flag staying off, Channel with a fixture flag appearing, and `@word` not counting; last-activity order and no cap of five; **Context** filter; open from **Today** marking read and keeping the companion; Esc return paths; browse list remaining beside a browse-opened stream; rail absent and overflow plus shortcuts reaching the nine jobs; agenda inspector staying on **Today**; **Call** banner over an open stream and hangup returning there; desktop chat notice opening the focused stream; reminder notice opening **Today** and the event.

Prior art: existing **Today** controller tests, chats/groups/channels list tests, palette tests, and shell tests that already name `main` and the Today view.

## Out of Scope

- Layouts A and B from the prototype.
- **Provider** work to fetch real mention or reply flags (Teams, Slack, Matrix, Talk, plugins).
- Treating the Mentions triage `@word` scan as a **Today** signal.
- Mail client and the planned unread-mail line.
- Calendar interiors, **Settings** forms, **MeetingStage** skin, light theme.
- Changing palette «Join next meeting», **QuietHours**, or **Call** notice policy beyond section restore.
- Folding the throwaway HTML into production.

## Further Notes

- Glossary: **Today**, **Hub**, **Context**, **UnifiedEvent**, **Conversation**, **MeetingChat**, **Channel**, **Call**, **MeetingStage**, **Account**, **Provider**, **Command Palette**, **DraftProposal**, **Person**.
- Prototype verdict: `spikes/today-loop`, variant C. The HTML stays throwaway.
- Current shipped **Today** behaviour that this spec replaces is still described in `docs/specs/today/spec.md` and `docs/specs/today-obsidian/spec.md`.
- Until a later **Provider** spec fills mention flags, **Today** reply rows in production are unread Directs. The Hub tests use fixture flags for Group and **Channel** membership.
