# The Tray Toggles the Hub Window

A left click on the Linux tray shows and raises the **Hub** window when it is not the focused window, and hides it when it is. Hiding removes the taskbar or dock button. The window close control hides the same way. The process, the tray, a **Call**, and a **MeetingStage** keep running. The icon stays visible for the whole run, including when the window is hidden and when no **Call** is up, so the desktop cannot drop the only way back. Quit lives only in the tray menu and ends the process at once, even during a **Call**. The **Hub** starts with the window visible. There is no setting and no extra shortcut for this gesture.

## Considered Options

- **Teams' left click, which only opens**: rejected. The second click has to put the window away.
- **Minimize to the taskbar**: rejected. A hidden **Hub** has no taskbar button, so the tray is the way back.
- **A tray status the desktop may hide while idle**: rejected. With no taskbar button, a hidden icon would leave no way back.

## Consequences

- The icon is one xbabel glyph. Idle is that glyph, normally visible. Ringing asks for attention. In a **Call**, including while dialing, the same glyph stays normally visible and carries a call emblem. An unread count for **Conversation**s and **Channel**s is drawn on top in every state: the exact sum, `99+` from 100, and nothing at zero.
- Right click opens the menu and does not show or hide. Middle click does nothing. A left click does not change the **Hub** section.
- **Settings** and the next-**UnifiedEvent** row show the window. **Call** actions from the menu do not.
- Windows and macOS trays are outside this decision.
