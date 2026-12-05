# Feature Spec: Tray Window

**Status:** ready-for-agent

## Problem Statement

The **Hub** already has a Linux tray. A click only raises the window. The menu only offers Answer, Reject, Mute, and Hangup, including when no **Call** is up. Closing the window leaves the process, and the idle icon uses a presence glyph the desktop is allowed to hide. The user cannot put the **Hub** away from the tray and get it back from the same icon, and the tray does not carry **Presence**, the next **UnifiedEvent**, or the unread **Conversation**s and **Channel**s.

## Solution

The tray icon stays for the whole run and uses one xbabel glyph. A left click shows and raises the **Hub** window when it is not the focused window, and hides it when it is. Hiding removes the taskbar or dock button. The window close control hides the same way. The process, a **Call**, and a **MeetingStage** keep running. The **Hub** starts with the window visible. Quit lives only in the tray menu and ends the process at once.

The menu, from top to bottom, offers the next joinable **UnifiedEvent** when that is the **Today** slot, then **Presence** when an **Account** can publish it, then the **Call** actions for the current **Call** state, then a separator when any of those rows is present, then **Settings**, then Quit. **Call** actions do not show or hide the window. **Settings** and the event row do. Labels follow the active **InterfaceLanguage**. The tooltip is the name xbabel.

This replaces the tray click that only raises the **Hub** ([ADR-0026](../../adr/0026-tray-toggles-the-hub-window.md), [ADR-0027](../../adr/0027-one-presence-choice-for-publishing-accounts.md)).

## User Stories

1. As a user, I want a left click to show and raise the **Hub** window when it is not the focused window, so that the icon brings it back.
2. As a user, I want that same left click to hide the **Hub** window when it is already the focused window, so that a second click puts it away.
3. As a user, I want a hidden **Hub** window to have no taskbar or dock button, so that the tray is the way back.
4. As a user, I want the window close control to hide the **Hub** the same way, so that closing and the second click agree.
5. As a user, I want hide to leave the process, the tray, a **Call**, and a **MeetingStage** running, so that putting the window away does not drop a session.
6. As a user, I want the **Hub** to start with the window visible, so that a launch is not a hidden tray icon.
7. As a user, I want the tray icon present from that start, so that I can hide the window immediately.
8. As a user, I want a right click to open the menu and neither show nor hide the window, so that the menu is not a second toggle.
9. As a user, I want a middle click to do nothing, so that it neither toggles the window nor opens the menu.
10. As a user, I want a left click to leave the **Hub** section where it is, so that showing the window does not jump to another section.
11. As a user, I want the icon to stay visible for the whole run, including when the window is hidden and when no **Call** is up, so that the desktop cannot hide the only way back.
12. As a user, I want one xbabel glyph on that icon, so that idle is not a presence glyph and a **Call** is not a different theme glyph.
13. As a user, I want ringing to ask for attention on that glyph, so that an incoming **Call** is visible from the tray.
14. As a user, I want ringing to carry no call emblem, so that attention and the in-call mark stay distinct.
15. As a user, I want dialing and a connected **Call** to keep the glyph normally visible and to add a call emblem, so that I can see a **Call** that is no longer ringing.
16. As a user, I want a **MeetingStage** alone to leave the glyph plain, so that a browser meeting is not drawn as a **Call**.
17. As a user, I want the unread number to be how many **Conversation**s and **Channel**s have a non-zero unread count, across every **Context**, so that the icon matches the whole **Hub** and not the active filter.
18. As a user, I want that number on the icon while idle, while ringing, and while a **Call** is up, so that the **Call** drawing does not replace it.
19. As a user, I want no number when that count is zero, so that a read **Hub** stays clean.
20. As a user, I want the exact count from 1 through 99, and `99+` from 100, so that the icon stays readable.
21. As a user, I want that number during **QuietHours**, so that quiet hours do not pretend the **Hub** is read.
22. As a user, I want the tooltip to be xbabel in either **InterfaceLanguage**, so that **Presence** and the count are not repeated there.
23. As a user, I want the menu to list the next joinable **UnifiedEvent** only when the **Today** slot is that event, so that the row is the same event **Today** already chose.
24. As a user, I want that row's label to be the event title, so that I recognise it.
25. As a user, I want a click on that row to show the window, open **Today**, and select that event, so that I land on it.
26. As a user, I want that click not to join the event, so that the tray does not enter a meeting on its own.
27. As a user, I want that row to disappear while a **Call** or a **MeetingStage** owns the **Today** slot, so that the tray does not offer an event I am already past.
28. As a user, I want a **Presence** submenu titled Erreichbarkeit in German and Presence in English, so that the title follows the **InterfaceLanguage** and is not the word Status.
29. As a user, I want that submenu only when at least one connected **Account** can publish **Presence**, so that an empty choice is not offered.
30. As a user, I want the four choices Available, Busy, Away, and Offline, in that order, with the labels the **Hub** already uses, so that the tray does not invent a second vocabulary.
31. As a user, I want one mark, and only when every publishing **Account** already agrees, so that a split is not drawn as a single choice.
32. As a user, I want no mark when those **Account**s disagree, until I pick a value, so that the menu does not prefer one **Account**.
33. As a user, I want that pick to go to every **Account** that can publish, and to skip any **Account** that cannot, so that one choice is the whole tray.
34. As a user, I want a **Call** to show a marked row Im Call or In Call that I cannot choose, and to leave the four choices visible and locked, so that the **Call** owns **Presence** until it ends.
35. As a user, I want dialing, ringing, and a connected **Call** all to lock **Presence** that way, so that an outgoing **Call** is included.
36. As a user, I want that lock not to hang up, so that the submenu is not a call control.
37. As a user, I want the InCall row to disappear when the **Call** ends, so that the four choices return.
38. As a user, I want the **Hub** to publish again the **Presence** those **Account**s agreed on immediately before the **Call**, so that the **Call** does not leave them on InCall.
39. As a user, I want no publication when they did not agree before the **Call**, so that the end of the **Call** does not invent a value.
40. As a user, I want that remembered value kept only in the running **Hub**, so that a restart follows what the **Account**s report and the configuration does not gain a **Presence** field.
41. As a user, I want a **MeetingStage** not to mark InCall and not to lock the four choices, so that a browser meeting is not a **Call**.
42. As a user, I want one rejecting **Account** to leave the others on the choice and to keep the mark, so that one failure does not undo the rest.
43. As a user, I want every targeted **Account** rejecting to return the mark to the previous agreement, or to no mark when there was none, so that a total failure is not drawn as success.
44. As a user, I want the existing **Hub** error sentence, in the active **InterfaceLanguage**, to name each rejecting **Account** by the label the **Hub** shows, so that I can tell which one failed.
45. As a user, I want that sentence on the **Hub**'s existing error line and not in a tray dialog, so that a hidden window does not grow a second error.
46. As a user, I want Answer and Reject, and no Mute or Hangup, while a **Call** is ringing, so that the tray matches the **Hub**.
47. As a user, I want only Hangup while a **Call** is dialing, so that the tray matches the **Hub**.
48. As a user, I want Mute and Hangup, in that order, while a **Call** is connected, so that the tray matches the **Hub**.
49. As a user, I want those **Call** rows to use the labels the **Hub** already uses, so that the language stays the one **InterfaceLanguage**.
50. As a user, I want a **Call** row that does not apply to be absent, not locked, so that idle and each **Call** state stay short.
51. As a user, I want those **Call** actions to drive the same controls as the **Hub** surface, so that the tray cannot take a different path.
52. As a user, I want those **Call** actions to leave the window as it is, so that Reject or Hangup does not pull the **Hub** forward.
53. As a user, I want **Settings** always in the menu, so that the section is one click away.
54. As a user, I want **Settings** to show the window and open **Settings**, so that a hidden **Hub** opens on that section.
55. As a user, I want Quit always below **Settings**, labelled Beenden in German and Quit in English, so that ending the process has one place.
56. As a user, I want a separator above **Settings** only when a row stands above it, so that an empty top does not start with a line.
57. As a user, I want Quit to end the process at once, including during a **Call**, with no confirmation, so that quit is not hide.
58. As a user, I want no Open row, no sign-out, and no notification list, so that the menu stays the rows above.
59. As a user, I want no **QuietHours**, no Be right back, no duration, and no separate Do not disturb in the menu, so that those stay out of **Presence**.
60. As a user, I want no **Settings** switch for starting hidden or for closing to quit, so that the gesture stays fixed.
61. As a user, I want no new global shortcut for show or hide, so that Mute, Answer, and Hangup stay the only three.
62. As a user, I want a missing tray service to keep the sentence the **Hub** already shows, and the **Hub** still running, so that a desktop without a tray is still a **Hub**.
63. As a user, I want this tray on Linux only, so that Windows and macOS are not pretended here.

## Implementation Decisions

- **One seam.** The **Hub** controller reports a tray snapshot and dispatches tray actions. A pure pointer decision, the function the shell calls, maps a left click and the window close control to show or hide from whether the window is focused. Tests drive the **Hub** and that function. They do not draw a window and do not talk to D-Bus. The StatusNotifier paints the snapshot and is not a second proof.
- **Snapshot.** The snapshot says the icon is always shown, whether attention is asked, whether the call emblem is on, the unread text, the tooltip `xbabel`, and the menu rows in order. Attention is on only while a **Call** is ringing. The emblem is on while a **Call** is dialing or connected. A **MeetingStage** alone sets neither. The unread text is absent at zero, the decimal count from 1 through 99, and `99+` from 100. The count is how many **Conversation**s plus how many **Channel**s have a non-zero unread count, in every **Context**. It is not a sum of those counts, and it is not the **Today** column.
- **Pointer.** Focused left click and the close control hide. Any other left click shows. Show and hide do not change the **Hub** section. Middle click has no effect. Right click opens the menu and does not show or hide. The shell starts with the window visible and does not hide it because the tray attached. Hide keeps the process. The shell's hide removes the taskbar or dock button. That removal is part of the shell behaviour and is not a window test.
- **Menu rows.** The event row is present only when the **Today** slot is that **UnifiedEvent**. Its label is the event title. Choosing it sets the section to **Today**, selects that event, asks the shell to show the window, and does not join. **Call** rows follow the actions the **Hub** already offers: Answer then Reject while ringing, Hangup while dialing, Mute then Hangup while connected. They are absent otherwise. Choosing one calls the same control as the **Hub** surface and does not ask the shell to show or hide. **Settings** is always present and uses the **Hub**'s existing **Settings** label. Choosing it sets the section to **Settings** and asks the shell to show the window. Quit is always last. Its label is Beenden or Quit. Choosing it asks the shell to end the process, with no confirmation and no hide. A separator sits immediately above **Settings** only when at least one row precedes it. There is no Open row, no sign-out, and no notification list.
- **Presence.** The submenu is present only when at least one connected **Account** can accept a **Presence** choice. Its title is Erreichbarkeit or Presence. The choices are Available, Busy, Away, Offline, with the labels the **Hub** already uses for those **Presence** values. At most one is marked, and only when every publishing **Account** reports that same value. A choice is sent only to **Account**s that can accept it. While a **Call** is ringing, dialing, or connected, the submenu shows a marked, disabled InCall row with the existing InCall label, and the four choices stay visible and disabled. Choosing a locked row does nothing, including no hangup. When the **Call** ends, the InCall row is gone. If the publishing **Account**s agreed immediately before the **Call**, the **Hub** publishes that value again. If they did not, it publishes nothing. The remembered value lives only in the running **Hub**. The stored configuration and a **HubBackup** do not gain a field for it. A **MeetingStage** does not mark InCall and does not lock the choices.
- **Failures.** A publisher that rejects keeps the mark on the chosen value when at least one targeted **Account** accepts. When every targeted **Account** rejects, the mark returns to the previous agreement, or to no mark when there was none. The **Hub**'s existing error sentence, in the active **InterfaceLanguage**, names each rejecting **Account** by the label the **Hub** shows. The snapshot carries no tray dialog.
- **What does not grow.** **Settings** gains no switch for starting hidden or for closing to quit. Show and hide gain no shortcut. The three existing shortcuts stay Mute, Answer, and Hangup. A missing tray service still yields the sentence the **Hub** already returns, and the **Hub** still runs. The single-**Call** rule is unchanged. Publishing is an accept-choice operation on the presence publisher the **Hub** already talks to. A recording publisher is enough for the proof. A Teams wire that publishes **Presence** is not part of this program.

## Testing Decisions

A good test asserts the snapshot the **Hub** reports and the **Hub** state a chosen row leaves behind. It asserts the pointer decision as show, hide, menu, or nothing. It does not draw GPUI, does not open a session bus, and does not publish **Presence** to Teams.

- **Hub controller.** The snapshot follows the **Call**, the **Today** slot, the unread **Conversation**s and **Channel**s, and the publishing **Account**s. Dispatch of a **Call** row hits the same control as the in-app surface and does not ask to show the window. The event row selects that **UnifiedEvent**, opens **Today**, asks to show, and does not join. **Settings** opens **Settings** and asks to show. **Presence** fans out, locks, restores, and reports the existing error sentence. A missing tray service still returns the existing sentence. The stored configuration does not gain a **Presence** field. Prior art is the recording-tray tests and the **Today** slot tests on the **Hub** controller.
- **Pointer.** Focused left click and the close control hide. A left click that is not focused shows. Middle click does nothing. Right click is the menu and not a show or a hide. None of those change the **Hub** section.
- **Not a seam.** StatusNotifier painting, the taskbar button, and the glyph pixels have no automated test. A manual check on the Linux desktop confirms hide, the emblem, attention, and `99+`.

## Out of Scope

- Windows and macOS trays.
- A Teams, Graph, or other Provider wire that publishes **Presence**. The **Hub** rule is in scope. The network call is not.
- A **Presence** control inside the **Hub** itself. While the tray service is missing, this program does not add a fallback control.
- Do not disturb as its own value, Be right back, a duration, and **QuietHours** as a tray row.
- Sign-out, an Open row, and a notification list.
- A **Settings** switch or a new shortcut for show, hide, or quit.
- Joining a **UnifiedEvent** from the tray.
- A second unread counter, or changing which messages count as unread.
- Persisting the chosen **Presence** or the pre-**Call** value in configuration or a **HubBackup**.
- A second **Call**, Hold, or any change to SIP audio and the three existing shortcuts.

## Further Notes

The live-telephony story that a tray click raises the **Hub** is superseded for the left click by ADR-0026. The snapshot's show request still raises. It is now one outcome of the pointer decision, not the result of every click.

The idle tray used a presence-themed glyph and a status the desktop may hide. Both go away. Idle stays shown, on the xbabel glyph, with no emblem and no attention.
