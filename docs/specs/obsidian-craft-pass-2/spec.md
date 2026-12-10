# Feature Spec: Obsidian Craft Pass 2

**Status:** ready-for-agent. Twenty-six tickets under `issues/` (15–19 joined after the review sweep, 20–24 after the close-out screenshot run, 25–26 after its second run): 01 ∥ 02; then 03 ∥ 04 ∥ 06 ∥ 07 ∥ 08 ∥ 11; 04 → 05; 08 → 09 → 10; 12 after 01, 02 and the merge of local-call-transcript, then 13; 20 → 21 → 22 (shared Settings files) ∥ 23 ∥ 24; 25 ∥ 26; all → 14.

Follows [obsidian-remaining-screens](../obsidian-remaining-screens/spec.md), which brought the list headers, the **Personen** list, and the **Settings** navigation onto the **Today** / **Call** cockpit level. This pass covers everything that pass left behind. A screen-by-screen audit of `main` at `6de9ce1f3` (2026-12-09) found the gaps below.

## Problem Statement

**Today**, the command palette, the **Personen** list, and the list headers read as one calm product. Everything the user meets one click further does not:

- **Visible copy leaks the code vocabulary.** The **Hub** shows «CalendarSources (3)», «SpeedDial», «HubBackup», «NewsFeed», «DraftProposals», raw ids such as «Sources: teams:org:4 (Work)», and a full iCal UID. An English **Hub** also shows German sentences («2 gelesen», «Arbeit (08-18h)», «Privat (08-22h)»).
- **Conversation and Channel view:** the header carries six worded text buttons (Call, Video, Summarize, Translate, Mails, Back). The user's own messages show the **Account** label and a broken monogram («T-»). An image is cut off at the bottom. A long forwarded mail renders as one unbroken wall of text. With nothing selected, the view shows a bare sentence instead of the calm empty state.
- **Lists:** **Conversation** rows are not the elevated cards **Personen** has; rows without a preview are shorter than the others; a row without a name renders blank; the «Search or call a person …» field is narrower than its column. The **Channels** list lacks the `All | Unread | @Mentioned` filter, shows the **Account** label where the time belongs, and shows tiny logos. The new-chat form turns «+» into a worded «Cancel», adds a second search field, and hides the whole list.
- **Calls:** the side column has two fields that do the same thing, bare «Join» and «Call» text, the label «SpeedDial», and history rows with the **Account** label and no avatar or direction.
- **Drafts:** no header, a link-coloured filter note, a text-only empty state, and a preview card stretched to the bottom of the window.
- **Calendar chrome:** the view switch reads «1 Day / 2 Week / 3 Month / 4 Agenda» (the digits are no shortcut), «Sync now» is text, the inspector is headed «INSPECTOR» and dumps the iCal UID, the agenda repeats «| Sources: 1» on every row and is not grouped by day, and the event editor replaces the whole grid, makes the header jump, and takes the date as ISO free text with no visible target **CalendarSource**.
- **Personen:** the new-**Person** form sits unframed in the list with bare «Save» / «Cancel», and Save does nothing at all, with no message, when no writable **AddressBookSource** is switched on.
- **Settings:** cards stay about 460px wide on a wide window; the config and database paths repeat under every page; every on/off choice is a pair of radio pills; «Device check» and «Refresh devices» look like radio rows; the Backup page uses larger labels than every other page; Babelfish takes the translation language as free text («de-CH»); the **Account** card wraps a full CalDAV URL over five lines and lists its capabilities as code names; the card headed «Remove account» actually lists every **CalendarSource** of every **Account**.
- **Rail:** Groups and **Personen** share the same icon.

## Solution

Bring every remaining main screen onto the **Today** / **Call** cockpit level with three shared components, one copy rule, and one ticket per screen. No **Provider**, persistence, or data model changes.

1. **Shared components:** a switch for every on/off choice, a segmented control for a small set of values (calendar view, RSVP), and one row card used by **Personen**, Chats, Groups, and **Channels**. The existing icon button and calm empty state stay as they are.
2. **Copy rule:** visible text never shows a compound glossary identifier or a raw id; it uses plain words in the active **InterfaceLanguage**. A guardrail check enforces it.
3. **Screens:** **Conversation** / **Channel** view, the three lists and the new-chat form, **Calls**, **Drafts**, calendar chrome (header, inspector, agenda, editor), **Personen** (form, no-address-book hint, detail), and **Settings**.
4. **Rail:** Groups get `MessagesSquare`; **Personen** keep `Users`.

## User Stories

### Visible copy

1. As a user, I want the **Hub** to speak plain words («Kalender», «Kurzwahl», «Sicherung», «Feed», «Entwürfe»), so that I never read a code identifier.
2. As a user, I want no raw id (a **Provider** account id, an iCal UID) anywhere in the **Hub**, so that the screen stays readable.
3. As a user with an English **Hub**, I want every sentence in English, including read receipts and the quiet-hours labels, so that the **InterfaceLanguage** holds everywhere.
4. As a maintainer, I want the guardrail to fail when catalog copy contains a compound glossary identifier or a raw id, so that the leak does not come back.

### Shared components

5. As a user, I want every on/off choice to be one switch, so that I can tell a binary setting from a choice between values at a glance.
6. As a user, I want a choice between two or more values (text size, language, interval, noise suppression, startup section) to stay a row of pills, so that I see every value at once.
7. As a user, I want the calendar view and the RSVP answer as a segmented control, so that the active value is obvious.
8. As a user, I want **Person**, **Conversation**, and **Channel** rows to share one card (avatar inside, name, secondary line, hover wash, Champagne active bar, one fixed height), so that every list behaves the same.

### Conversation and Channel view

9. As a user, I want Call, Video, Summarize, Translate, Mails, and the inspector toggle as icon buttons with the old label as tooltip, so that the header is as calm as the list header.
10. As a user, I want Back as an `ArrowLeft` icon at the left of the header, so that leaving the **Conversation** is where my eye starts.
11. As a user, I want my own messages labelled «Du» / «You» with my own avatar, so that I am not shown an **Account** label as a sender.
12. As a user, I want my own monogram built from the **Account**'s display name without dashes or symbols, so that it never reads «T-».
13. As a user, I want a message longer than about twelve lines folded with «Mehr anzeigen» / «Show more», so that one forwarded mail does not bury the stream.
14. As a user, I want an image in the stream shown whole at its own aspect ratio, at most 480 × 360 px, so that nothing is cut off.
15. As a user, I want the calm icon empty state with the section's icon when no **Conversation** or **Channel** is selected, so that the view never looks broken.

### Lists and new chat

16. As a user, I want a **Conversation** without a name to fall back to its **Participant** names, and to «Unbenannter Chat» / «Untitled chat» when it has none, so that no row is blank.
17. As a user, I want the «Search or call a person …» field to fill the column, so that it lines up with the filter field.
18. As a user, I want the **Channels** list to offer `All | Unread | @Mentioned` like Chats and Groups, so that I can triage **Channel**s the same way.
19. As a user, I want a **Channel** row to show the time of the latest message on the right and the **Provider** micro-icon on the logo, so that the **Account** label does not crowd the row.
20. As a user, I want **Channel** and team logos at 34px with a 6px radius, so that they match the avatars in the other lists.
21. As a user, I want «+» to open one card at the top of the list with a single «To: person, name, or email» field and its hits below, so that starting a chat needs one field.
22. As a user, I want the list to stay visible while the new-chat card is open, and to close the card with an `X` icon button or Escape, so that I do not lose my place.

### Calls

23. As a user, I want one «Call» card with a single field for a **Person**, a number, or an email and a `Phone` icon button, so that I do not have to choose between two identical fields.
24. As a user, I want a «Join meeting» card with the link field and a `LogIn` icon button, so that joining is its own clear action.
25. As a user, I want my **SpeedDial** list in a card titled «Kurzwahl» / «Speed dial», so that the label is a word.
26. As a user, I want each call history row as a row card with avatar, direction icon (outgoing, incoming, missed), duration, and date, with the **Provider** micro-icon instead of the **Account** label, so that the history is scannable.

### Drafts

27. As a user, I want **Drafts** to open with a header (`FileText` icon, title, count pill), so that it reads like the other sections.
28. As a user, I want the **Context** filter note in muted text and the calm icon empty state when there is no **DraftProposal**, so that the section looks finished when empty.
29. As a user, I want the preview card only as tall as its content, so that an empty preview is not a tall empty box.

### Calendar chrome

30. As a user, I want the calendar view switch as «Tag | Woche | Monat | Agenda» / «Day | Week | Month | Agenda» without digits, so that the labels are words.
31. As a user, I want «Sync now» as a `RefreshCw` icon button with the old label as tooltip, so that the header has one filled primary action.
32. As a user, I want the inspector without the «INSPECTOR» label and without the iCal UID, so that it shows only what I act on.
33. As a user, I want the inspector to name the **CalendarSource** with its colour dot instead of a **Provider** id, so that I know which calendar holds the **UnifiedEvent**.
34. As a user, I want a small «Read only» badge only when the **UnifiedEvent** is read-only, so that a writable one carries no status noise.
35. As a user, I want RSVP as a segmented «Zusagen | Vielleicht | Absagen» / «Accept | Maybe | Decline» and Summarize / Translate as icon buttons, so that the inspector matches the **Conversation** header.
36. As a user, I want the agenda grouped under one date heading per day, without «Sources: n», so that I read the agenda like a schedule.
37. As a user, I want the join action in the agenda as an icon button carrying the meeting platform logo, so that «Join (Teams)» does not crowd the row.
38. As a user, I want the event editor in the right column where the inspector sits, with the grid still visible and the header unchanged, so that I can plan against my week.
39. As a user, I want to pick the date with a mini month instead of typing an ISO date, so that I cannot enter a malformed date.
40. As a user, I want to see and choose the target **CalendarSource** for a new **UnifiedEvent**, preselected with the default **CalendarSource** of the active **Context**, so that I know where it will be saved.

### Personen

41. As a user, I want the new-**Person** form as a card with labelled fields and a visible **AddressBookSource** choice, so that I know where the **Person** goes.
42. As a user, I want `UserPlus` to show «Schalte unter Settings → Accounts ein Adressbuch ein» / «Switch on an address book under Settings → Accounts» with a jump there when no writable **AddressBookSource** is on, so that Save never silently does nothing.
43. As a user, I want the **Person** detail on the same level as the list (header with avatar and name, reach-out actions as icon buttons, mail and phone as rows), so that the section is finished end to end.
44. As a user, I want the directory group label in sentence case («Verzeichnis» / «Directory») and **DirectoryPerson** hits without the **Account** label as a secondary line, so that the group reads calm.

### Settings

45. As a user, I want **Settings** cards to fill the available width up to the **Today** content measure, so that a wide window is not mostly empty.
46. As a user, I want the config and database paths only on the Backup page, so that every other page ends with its content.
47. As a user, I want «Device check» and «Refresh devices» as buttons, so that they read as actions rather than choices.
48. As a user, I want the Backup page to use the same label size as every other page, so that it does not look like another app.
49. As a user, I want Babelfish's translation target as a choice between the **InterfaceLanguage**s, so that I cannot type an invalid language tag.
50. As a user, I want the **Account** card to show its server URL on one truncated line and its capabilities as plain-word chips («Kalender», «Chat», «Mail», «Adressbuch», «Präsenz»), so that the card stays compact.
51. As a user, I want the card that lists every **CalendarSource** across **Account**s headed «Alle Kalender» / «All calendars», so that its title matches its content.
52. As a user, I want every on/off choice in **Settings** (notifications, open at login, music mode, mirror, Jitsi in the **MeetingStage**, Babelfish, each **CalendarSource**) as the shared switch.

### Rail

53. As a user, I want Groups to carry `MessagesSquare` in the rail and in the Groups header, so that Groups and **Personen** are no longer the same icon.

## Implementation Decisions

- **Seams.** Four existing seams, no new one:
  1. `HubController` view data: every sentence, count, row model, placeholder, sender label, fallback name, agenda day grouping, inspector **CalendarSource** label, **Account** capability chips, the no-address-book hint, and which mode the calendar's right column is in (inspector or editor).
  2. The `surface` module: tokens and geometry of the switch, segmented control, and row card; the **Settings** card measure; the stream image bounds; the fold threshold.
  3. Shell wiring: `ui_*.rs` and `main.rs` call those controller methods.
  4. The guardrail script for the copy rule.
- **Copy rule.** Added to «Visible copy» in `CODING_STANDARDS.md`: catalog output never contains a compound glossary identifier (a CamelCase term such as **CalendarSource**, **HubBackup**, **NewsFeed**, **DraftProposal**, **MeetingStage**) or a raw id (a **Provider** account id of the form `provider:kind:n`, an iCal UID). Glossary terms that are plain words (**Person**, **Call**, **Channel**, **Context**) stay allowed. `check-agent-guardrails.sh` scans the catalog sources for those patterns inside returned string literals, with an allowlist file for deliberate exceptions, following the existing `guard-allowlists/` pattern.
- **German in an English Hub.** Each leak becomes a catalog method keyed by a stable code (see «Visible copy»); the read receipt and the quiet-hours labels get English sentences.
- **Switch vs pills.** The switch is for exactly two states that mean on and off. A choice between values stays pills, even when there are only two values (language, text size).
- **Row card.** One component replaces the per-list row markup in **Personen**, Chats, Groups, and **Channels**. Height is fixed whether or not a secondary line exists. The **Channel** logo uses the squircle avatar shape at the same 34px.
- **Own sender.** The stream labels the user's own messages with the localized «Du» / «You» and the user's own avatar. The **Account** label appears only in the «Antworten als» / «Reply as» strip. Monograms drop non-letter characters before taking initials.
- **Folding.** A message folds after twelve rendered lines; «Show more» expands it in place and does not persist.
- **Calendar right column.** The column has two modes, inspector and editor. «+ New event» and «Edit event» switch it to editor mode; Save and Cancel return it to the inspector of the saved or previously selected **UnifiedEvent**. The calendar header never changes height or style between modes.
- **New-chat card.** The «+» action opens a card above the list rows; the rows stay rendered beneath it. One field drives the existing directory search. Escape closes the card when its field is focused.
- **Calls column.** The two search fields merge into one that keeps everything the current person search offers (directory hits, number, email).
- **Personen without an address book.** `UserPlus` checks for an enabled, writable **AddressBookSource** first. Without one it shows the hint and a control that opens **Settings** at the **Account**s area. [ADR-0028](../../adr/0028-explicit-address-book-writes.md) is unchanged: a new **Person** is only written to the chosen source.
- **Settings width.** Cards use fill-available width capped by the **Today** content measure ([ADR-0020](../../adr/0020-hub-shell-layout-geometry.md) fill-vs-measure).
- **Babelfish target language.** The choice offers the **InterfaceLanguage**s; the stored value keeps its current format, so an existing configuration still reads.
- **Rail icon.** Groups move to Lucide `MessagesSquare`. Neither [ADR-0023](../../adr/0023-icon-rail.md) nor [ADR-0029](../../adr/0029-chats-groups-and-channels-rail.md) fixes an icon, so no ADR changes.
- **Ticket order.** One ticket builds the three shared components; one ticket adds the copy rule and its guardrail; each screen is one ticket blocked by the components ticket. The **Settings** ticket is also blocked by the merge of [local-call-transcript](../local-call-transcript/spec.md), which adds the «Transkription» page to the same files.

## Testing Decisions

- **A good test** drives the seam the user story names and asserts what the user would see: the sentence in the active **InterfaceLanguage**, the count, the row's label, the mode of the right column. It does not assert private helpers or markup structure.
- **`HubController`** tests cover every copy, count, label, fallback, grouping, and mode decision above, each in German and English where copy is involved. Prior art: the `HubController::personen_list_header` and `personen_list_placeholder` tests of [obsidian-remaining-screens](../obsidian-remaining-screens/issues/02-personen-obsidian-list.md), and the catalog tests next to each `catalog_*` module.
- **`surface`** tests cover the geometry and token roles of the switch, segmented control, and row card, the **Settings** measure cap, the image bounds, and the fold threshold, headless like the existing `surface` tests. Per `CODING_STANDARDS.md` these close the geometry checkboxes without a second controller seam.
- **Shell wiring.** Every story naming a visible control has a checkbox naming its `ui_*.rs` file and `main.rs`; it stays open until those files call the controller method ([issue tracker](../../agents/issue-tracker.md)).
- **Guardrail.** A script test in the style of the existing `scripts/test-guardrail-*.sh` feeds a catalog string with a compound glossary identifier and one with a raw id and expects the check to fail, then expects the real tree to pass.
- **Visual evidence.** No pixel snapshots. The closing ticket repeats the screen-by-screen screenshot run of the audit as evidence for the PR.

## Tickets

- [01: Shared controls — switch, segmented control, row card](issues/01-shared-controls.md)
- [02: Visible-copy rule and guardrail](issues/02-visible-copy-rule.md)
- [03: Conversation and Channel view](issues/03-conversation-view.md)
- [04: Chats, Groups, and Channels lists](issues/04-conversation-lists.md)
- [05: New-chat card](issues/05-new-chat-card.md)
- [06: Calls side column](issues/06-calls-column.md)
- [07: Drafts](issues/07-drafts.md)
- [08: Calendar header and inspector](issues/08-calendar-header-and-inspector.md)
- [09: Agenda grouped by day](issues/09-agenda-by-day.md)
- [10: Event editor in the right column](issues/10-event-editor-in-right-column.md)
- [11: Personen form, address-book hint, and detail](issues/11-personen-form-and-detail.md)
- [12: Settings pages](issues/12-settings-pages.md)
- [13: Settings Accounts](issues/13-settings-accounts.md)
- [14: Close-out — empty allowlist and screen evidence](issues/14-close-out.md)

## Out of Scope

- The calendar grid geometry of the day, week, and month views (missing time axis, collapsing month cells, a week grid that stops at 21:00). That becomes its own spec, «Kalender-Raster».
- The Chats count that dropped from 12 to 9 after opening a **Conversation**; investigated separately as a possible list bug.
- Google People not being discovered as an **AddressBookSource** on a Google **Account**; investigated separately.
- **MeetingStage** pages, the **Call** cockpit during a live **Call**, and the tray window.
- Light theme, Layout Phase 2, new sections, and keyboard changes.
- Whether the «Alle Kalender» card is still needed next to the per-**Account** list; this pass only gives it a correct title.

## Further Notes

- The audit screenshots were taken from a live **Hub** with real **Account** data and stay outside the repository.
- The **Person** detail could not be captured, because no **AddressBookSource** is available on the audited machine. Its ticket derives the layout from [people](../people/spec.md) and the patterns above and captures a screenshot while implementing.
