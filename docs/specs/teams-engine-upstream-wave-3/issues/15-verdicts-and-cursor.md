# 15: A verdict for everything else, then the cursor moves

**Status:** done

**Blocked by:** 01 to 14

**Touches:** vendor/teams-engine/UPSTREAM_LEDGER.md, vendor/teams-engine/UPSTREAM_CURSOR, docs/specs/hub-upstream-ui-ports

## What to build

Counted on 30.12.2026 up to upstream `fd078172`: 148 commits with an engine part and 636 without one are in no other ticket. They are calendar, search, files, teams administration, accessibility, the command line, translations, builds, tests and the look of the upstream app. The **Hub** has its own calendars and its own surface, so most of them end as skipped.

Read each one against our code, by area. A real gain for the **Hub** becomes a ticket in [hub-upstream-ui-ports](../../hub-upstream-ui-ports/spec.md). New commits that landed meanwhile are part of the next wave.

## Acceptance criteria

- [x] Every commit after the cursor up to `fd078172` has a ledger row, or falls under an area row that names its range and reason
- [x] Every **Hub** port worth building has a ticket
- [x] `UPSTREAM_CURSOR` stands at `fd078172` after tickets 01 to 14 are done or have their verdict

## Engine commits to judge

- `353a49b1` fix(composer): Persian, Arabic and Hebrew lines start at the right and keep their numbers (#1420)
- `52688b71` build(deps): upgrade quick-xml to 0.43 for the attribute hash fix (#1369)
- `d46923d5` feat(calendar): pick a meeting room or type a location for a new meeting (#1422)
- `65f76d16` fix(build): the Linux release builds on Ubuntu 22.04 again (#1444)
- `d0b10790` fix(calendar): long room lists show availability as you scroll (#1452)
- `69ded614` fix(recap): an audio-only recording of a meeting with & or ' in its name shows as audio only (#1462)
- `5184f065` fix(calendar): replying to a whole meeting series is sent (#1433)
- `9d62798c` feat(ui): a mouse wheel scrolls smoothly instead of jumping three lines (#1494)
- `01f33b85` fix(composer): pasting over formatted words no longer quits the app on macOS (#1499)
- `cf71d1b1` feat(search): people, chats and messages in the order of Teams' own search (#1414)
- `3001f356` feat(calendar): see colleagues' calendars beside your own, or merged in one grid (#1451)
- `44389fc0` fix(calendar): people's calendars stay right after a failed save, a quit or a colour change (#1513)
- `761afb2b` feat(chat): show Teams' sent and seen icons, or ticks if you prefer (#1405)
- `c50ee853` fix(i18n): the date picker's calendar and the text field menu are in Brazilian Portuguese (#1540)
- `22c0146b` feat(sidebar): sort a section by recent activity, as Teams does (#843)
- `1fcf5b86` fix(chat): a drag after a double-click selects whole words
- `c5368cb4` feat(presence): schedule out of office automatic replies (#773)
- `5a5b4e2e` test: the document hosts of the Open in menu are a link check
- `607e277a` feat(calendar): meeting actions for invited people in the full view (#1124)
- `2d3c090e` feat(calendar): new meetings can be all day, private, and have optional people, a reminder and categories (#1518)
- `b2681f1b` feat(mcp): list calendar details behind a separate permission (#940)
- `521f9264` feat(mcp): agents find recorded meetings and read older occurrences' transcripts (#1188)
- `51fdd425` feat(calendar): organizers can edit a meeting from its details (#538)
- `09201091` fix(composer): cells copied from LibreOffice on X11 paste as a table, not as a picture (#815)
- `6e12c579` feat(search): search shows people, suggestions and all results as in Teams (#1554)
- `bbc46826` feat(channels): read which channels use the Conversations layout (#1555)
- `4e74f1ee` fix(calendar): Duplicate leaves the old meeting's join link and passcode out (#1563)
- `018d9b8a` fix(search): the first search after a start shows people, earlier searches and files at once (#1568)
- `014a1a11` feat(chat): unsent drafts are the same here and in Teams (#1574)
- `779338ff` feat(search): hide the messages of apps and bots (#1576)
- `aea96816` fix(calendar): meeting texts for agents come without Outlook's styles (#1581)
- `fb401954` fix(composer): the input method and emoji windows open at the cursor at any zoom
- `31746200` feat(notify): control native message alerts and unread badges independently (#1588)
- `d5dac259` fix(calendar): all-day events of two calendars merge only on the same day (#1599)
- `fd86d30c` feat(sidebar): give chat sections an icon (#1216)
- `545aed99` fix(linux): the input method's candidate window opens at the text cursor from the first key
- `fe45b176` fix(i18n): the date picker's calendar and the text field menu are translated in six more languages (#1609)
- `f9e1706d` feat(chat): show only the unread chats of a section, and see who read your message
- `7ac8b3ed` fix(chat): the Copilot button shows only with a Copilot licence (#1629)
- `c918c68b` fix: eleven bugs in calls, chat and settings, the Files page and a scheduling assistant
- `2175aa9b` fix: more answers to review comments on merged pull requests
- `5992d79d` feat(calendar): pick the time zone of a new meeting
- `4bc8df77` feat(search): meetings in the search, as in Teams
- `4c45a5d2` fix(chat): a clipboard with only HTML is pasted too (#1636)
- `96c9d1e7` fix(calendar): meeting and out of office dates and times follow your language and region (#1642)
- `f667b93c` feat(calendar): save an event as an .ics file
- `3ed17905` fix(i18n): the date picker's calendar and the text field menu are translated in every app language (#1646)
- `45fc58db` feat(channels): leave a team from its menu
- `a69a3b58` feat(chat): show the tabs people added to a group chat
- `ec7eee93` feat(calendar): repeat a new meeting like in Teams, on picked days and every few weeks or months (#1674)
- `38b08583` feat(search): find pictures in the Images tab
- `af21f935` feat(composer): change the text of a sticker or meme before you send it
- `fb2d91d8` feat(teams): owners change the role of team members and remove them
- `dbb07de4` feat(teams): owners add members to a team
- `a204c367` feat(teams): join a public team, or one with a code
- `034b243e` feat(files): folders linked to a channel show in its files, such as Class Materials
- `37f96b5e` feat(appearance): read the app bar order from the Teams account (#1690)
- `2cc3b491` fix(linux): the input method works again after it was restarted (X11)
- `0b9d994a` feat(appearance): save the app bar order to the Teams account (#1692)
- `82891270` fix(app): a chat you leave stays hidden, and two answers to review comments
- `c81f6f64` feat(chat): copying is off in chats and channels where Teams forbids it
- `bab12c8e` feat(recap): "Remove expiration" keeps a recording for good
- `1d497791` feat(chat): schedule messages with mentions (#1703)
- `a94efbc6` feat(chat): remind me about a message, synced with Teams
- `5ef1b33c` fix(mcp): an agent sees no read receipts while the account has them off
- `864de3cb` feat(files): display existing SharePoint folder colors (#1712)
- `bf270a58` feat(calls): add in-call Meeting info side panel with dial-in numbers and Copy join info (#1722)
- `83089d12` feat(calendar): drag a meeting you organize to another time (#1732)
- `ae6c0c8e` feat(calendar): print a meeting from its form (#1735)
- `b70dddb3` feat(log): the diagnostics log names frames that take long to draw
- `dac47f7b` fix(notify): move unanchored notification cards on macOS and X11 (#1745)
- `babd5981` feat(files): download a channel library folder as ZIP (#1751)
- `64752742` fix(calendar): an appointment without guests reads Delete, not Cancel meeting (#1766)
- `570dfcd2` test(presence): say where the fields of the status message come from
- `b3e1234b` feat(cli): show, delete and forward a meeting with the teams command
- `4cfa762e` feat(calendar): filter the calendar by kind of event, as in Teams (#1774)
- `fe34590d` fix(files): a folder download no longer ends after two minutes of a large file
- `16336b87` fix(calendar): all-day series with an end date no longer disappear (#1793)
- `c133c42a` fix(calendar): a CalDAV location no longer breaks the meeting link (#1796)
- `3b02663a` feat(calendar): show a second time zone in the time strip (#1749)
- `eada8439` feat(presence): people you follow are kept in your Teams account
- `b88528a6` Remove an agent from the chat members popup (#1830)
- `650f2bfc` feat(channels): chat-style composer in a Conversations channel, and short Conversations rest at the bottom (#1831)
- `d3c05f88` feat(channels): create a team (#1845)
- `f5468326` feat(channels): store the follow and read state of Conversations from the channel feed (#1853)
- `95330de1` feat(calendar): show people listed under Other calendars in Outlook (#1847)
- `4b63e80f` perf(conversation): reuse messages while typing (#1850)
- `515d58a6` feat(chat): send a reply to the Conversation and to the chat (#1846)
- `7e601751` feat(calendar): the calendar list shows the teams of your org chart, as in Teams
- `2cb30687` fix(chat): selecting text in a card no longer scrolls the chat (#1874)
- `29c0b691` feat(files): on Windows, Office files and PDFs open inside the app
- `83537c37` test(files): allow the SharePoint address in the document view
- `db393b81` feat(shared-channels): shared channels are listed and marked as in Teams (#1894)
- `1f02f062` feat(notify): reply to a message right in its macOS alert (#566)
- `e99ea2ae` fix(cards): URL task dialogs open inside the main window on Windows (#1906)
- `0946c0bd` feat(composer): add files, pictures and delivery options when you edit a sent message
- `a5a672db` feat(channels): keep the follow state of Conversations and posts in step with Teams (#1931)
- `134b9469` feat(channels): switch standard channels between Posts and Conversations (#1936)
- `aaa3bcf5` fix(sign-in): the token renewal works behind Defender for Cloud Apps
- `5273eac8` test(personal): the renewal test does not depend on which of two requests comes first
- `ff73a743` fix(linux): the mouse wheel scrolls over remote desktop on Wayland (#1953)
- `509ffe9f` feat(presence): show out of office alongside availability like Teams (#1957)
- `be3d6033` fix(windows): minimize, maximize and close look like in other Windows apps
- `ef8f79c0` feat(teams): list, create, rename and delete the tags of a team (#1966)
- `afc3cfd8` feat(files): Manage access for verified direct channel-library grants (#1753)
- `9616b46d` fix(calendar): a mailbox on an own Exchange server no longer reloads Teams at each start
- `aa394f18` chore(i18n): add Greek (el) UI translation (#1983)
- `8469fad1` test(calendar): all-day and cancelled events of an own Exchange server
- `d2e8a4fa` fix(chat): copying from a message keeps the links and the formatting
- `394fd789` feat(notifications): messages of your priority contacts come through Do not disturb
- `c12b0e04` fix(composer): the GIF tab shows that it is loading, and its previews load faster (#2159)
- `b1b58c18` fix(text): Greek words stay whole at the end of a line and on a double click (#2161)
- `66cb4c6d` fix(composer): the GIF search uses the app language instead of German (#2160)
- `4baca29b` fix(calendar): no more people's calendars error for on-premises mailboxes (#2168)
- `e1525c49` feat(chat): accept or block a chat from somebody new
- `dcbe46dd` fix(ui): a click ends the tooltip, so no second profile card and no tooltip over a menu
- `43159a5c` fix(ui): a submenu opens to the other side when there is no room
- `b98e7bd2` feat(channels): leave a private or shared channel, and see why a channel takes no messages
- `47416616` feat(files): download a mixed library selection as one ZIP (#2169)
- `f4aca01d` feat(chat): messages that the organization blocked or that may be harmful are marked
- `c951c06f` feat(links): web links go through Safe Links when the organization uses it
- `438b24ee` feat(calendar): cancel a meeting with a note, or a whole series at once
- `5aece20a` feat(chat): pinned messages, a new group picture, removed apps and deleted older messages have their line in the chat
- `6d7d968a` feat(teams): owners accept or deny people who ask to join
- `b5b3dcbd` feat(activity): right-click an entry to mark it unread, delete it or turn its kind off
- `9d7c5016` feat(search): from:, with:, in:, is:, has: and filetype: narrow a search, and files have filters
- `802b37bd` feat(accessibility): screen readers read the chat list and the app bar (#2173)
- `7498f33a` feat(teams): owners rename, archive, restore and delete a team
- `84c16b12` feat(meetings): the attendance report shows a summary, roles and every join, and can be saved
- `02771e49` feat(notifications): a banner tells about invitations, updates and cancellations
- `dca0fb95` feat(calendar): the Agenda view lists the coming events by day
- `00e16897` feat(accessibility): screen readers read the messages of a chat and a channel (#2183)
- `dcc35aed` feat(meetings): request access to a recording you may not open
- `7a5acdbc` feat(chat): messages and calls past the retention policy of your organization are gone here too
- `b484af8a` fix(input): show Ctrl+V/Cmd+V instead of Shift+Insert in Paste menu (#2187)
- `9eea94ab` fix(ui): 23 small differences from Teams in chats, calls and small windows
- `4d7831bc` feat(teams): the settings and channels of a team on its page
- `4a9d7123` feat(teams): owners change the picture and the privacy of a team
- `d8b9f203` feat(settings): a Privacy page with VIPs, blocked contacts and attendance reports
- `4d40edf0` feat(calls): sign language mode keeps your interpreters large in meetings
- `e7323a99` fix(calendar): no reminder for a meeting deleted on another device (#2191)
- `dc17ca67` feat(chat): see before sending who can't open a SharePoint link, and give access
- `cc221aea` fix(calendar): the sensitivity label of a meeting stays when the week reloads
- `750d3147` feat(accessibility): the buttons beside the messages have names and can be pressed (#2195)
- `71f43632` fix(calendar): no people's calendars entries for on-premises mailboxes
- `57a4faf7` feat(accessibility): the fields and dialogs of a card have names and can be filled in (#2207)
- `b87beb8a` feat(messages): send a blocked message anyway, or report it to the admin
- `70de914d` feat(chats): set up workflows from the menu of a chat or channel

## Comments

- 2026-12-31: The engine commits with something for the **Hub** have a row in the ledger, the rest stand under «Areas» there, each commit once. Nine tickets, 23 to 31, went to [hub-upstream-ui-ports](../../hub-upstream-ui-ports/spec.md). The most important one is our own finding: a repeating event of an ICS or CalDAV calendar loses dates (ticket 23).
