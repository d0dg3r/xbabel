# Feature Spec: Teams Session Without a Window

**Status:** done

## Problem Statement

Teams chats stay stale until a browser is started by hand. The signed-in profile already exists, but the **Hub** only reads and sends while that **Account**'s Chromium **Session** is running. The window is up even when nobody needs to sign in, take a **Call**, or sit in a **MeetingStage**.

## Solution

Opening the interactive **Hub** starts one windowless Chromium **Session** per configured Teams **Account** from the saved profile (ADR-0015). The window opens to sign in, to carry picture and sound for a **Call** on the Teams client, and while a **MeetingStage** borrows that **Session**. Slack, Matrix, and Talk keep using the OS keyring. Teams chat tokens stay in the page (ADR-0004, ADR-0006). `--mcp` and `--check` do not start Chromium.

## User Stories

1. As a user, I want the interactive **Hub** to start a windowless **Session** for every configured Teams **Account** when it opens, so that chats update without a manual browser launch.
2. As a user, I want Teams Org and Teams Personal to start side by side, so that both inboxes are live.
3. As a user, I want one **Account** failing to start to leave the **Hub** and the other **Account** running, so that a missing browser binary or a locked profile does not take down the rest.
4. As a user, I want that failure to show as status only, so that I can see which **Account** did not start.
5. As a user, I want `--check` to leave every Teams **Session** down, so that a health check does not open Chromium.
6. As a user, I want `--mcp` to leave every Teams **Session** down, so that a headless tool session does not open Chromium.
7. As a user, I want Slack, Matrix, and Talk to keep restoring from the OS keyring with no browser, so that those chats do not grow a window.
8. As a user, I want no window while the probe is still loading, so that a slow Teams page does not flash a sign-in window.
9. As a user, I want no start control in Chats or Calls while the probe is still loading, so that I cannot start a second process for the same **Account**.
10. As a user, I want a running **Session** that needs sign-in to open the sign-in window by itself, so that I can log in without hunting for a button.
11. As a user, I want that sign-in window to open again when a connected **Session** later needs sign-in, so that an expired **Session** is recoverable in the same run.
12. As a user, I want the automatically opened sign-in window to go away once the probe is connected, with that **Account** restarted once without a window, so that the window does not stay up after login.
13. As a user, I want that restart to happen once for that sign-in, so that the **Hub** does not loop the window open and shut.
14. As a user, I want Stop to leave that **Account** down for the rest of the run, so that I can turn the **Session** off until next time.
15. As a user, I want closing the Chromium window to leave that **Account** down for the rest of the run, so that dismissing the window is the same as Stop.
16. As a user, I want a **Session** that exits on its own to stay down for the rest of the run, so that a crash does not relaunch Chromium in a loop.
17. As a user, I want the next **Hub** start to try a windowless **Session** again after Stop, a closed window, or an exit, so that I do not have to re-enable Teams.
18. As a user, I want the **Hub** to forget nothing called «Teams off», so that a Stop is only for the current run.
19. As a user, I want Settings to open the window on a connected **Session** and keep it until Stop or the next **Hub** start, so that I can look at Teams when I ask for it.
20. As a user, I want that Settings window to stay open across a connected probe, so that asking for the window is not undone by the sign-in rule.
21. As a user, I want Chats and Calls to show a start control only when the **Session** is down or needs sign-in, so that a live windowless **Session** has no extra launch button.
22. As a user, I want that start control to open the window, so that I can sign in from Chats or Calls after Stop.
23. As a user, I want a connected windowless **Session** to refresh the inbox, so that new **Conversation**s show up without a window.
24. As a user, I want a **Call** on the Teams client to show that **Account**'s window, so that picture and sound have a surface.
25. As a user, I want the window to return to the mode from before the **Call** when the **Call** ends, so that a windowless run goes back to having no window and a Settings window stays open.
26. As a user, I want an incoming **Call** during a borrowed **MeetingStage** to stay on that stage, so that the **Account** still has one surface.
27. As a user, I want a Teams meeting to show the same **Session** on the meeting URL, so that I do not get a second Chromium for that **Account**.
28. As a user, I want leaving that **MeetingStage** to restore the mode from before the borrow, so that chat returns to the Teams client without a second sign-in.
29. As a user, I want the other **Account** to keep its **Session** while one **Account** is signing in, in a **Call**, or in a **MeetingStage**, so that work and personal stay side by side.
30. As a user, I want the running **Session** to keep placing the calendar Graph token in the OS keyring, so that Outlook sync still follows the live **Session**.
31. As a user, I want Teams tokens to stay out of plain files, so that the zero-token rule still holds.
32. As a user, I want a down **Session** to keep the cached **Conversation** list, so that Stop does not empty the inbox.
33. As a user, I want history and send to wait until that **Account**'s **Session** is up, so that a down **Account** does not pretend it can send.

## Implementation Decisions

- **One seam.** The Hub session lifecycle decides, per Teams **Account**, whether Chromium starts, in which mode, and when it stops. A recording process spawner and a fake probe stand in for Chromium and for CDP. The interactive **Hub** open path is the only caller. `--mcp` and `--check` do not call it.
- **Modes.** Windowless is the steady mode after a normal start and after an automatically opened sign-in window reaches connected. The window is the mode for sign-in, for a **Call** on the Teams client, for a borrowed Teams **MeetingStage**, and for an explicit Settings request on an already connected **Session**.
- **One process.** Each Teams **Account** still has one Chromium. A mode change restarts that **Account**'s process. It does not start a second one. A connected **Call** still blocks a Teams meeting join. A **Call** during a borrow stays on the **MeetingStage** (ADR-0006).
- **Down for the run.** Stop, the process exiting because the window was closed, and the process exiting on its own all leave that **Account** down until the next **Hub** start. No config flag remembers an off **Account**. The next interactive open tries windowless again.
- **Sign-in.** A running **Session** whose probe is loading neither opens a window nor offers the Chats/Calls start control. `NeedsSignIn` opens the window, including after the **Session** had been connected. The automatic window restarts windowless once when the probe becomes connected. Closing it or stopping it does not open another window in the same run.
- **Start control.** Chats and Calls show it only when the **Session** is down or needs sign-in. Activating it opens the window. Settings can still open the window on a connected **Session**, and that choice survives until Stop or the next **Hub** start. A **Call** or **MeetingStage** restores whichever mode was in force before it, including a Settings window.
- **Teams Personal Call (changed 2026-12-09).** A Teams Personal **Call** does not show the window and does not restore a mode afterwards: the windowless page holds that **Call**, and a restart ends it. Sound plays from the windowless page. See `teams-personal-1to1-ring` ticket 02.
- **Other providers.** Slack, Matrix, and Talk attach as they do today, from config and the OS keyring, with no Chromium.
- **Calendar token.** A running Teams **Session** still installs the runtime Graph token into the OS keyring and drops it when the page has none. Nothing is written to `config.toml`, logs, or SQLite.
- **Failure.** A start error is status for that **Account**. The other **Account** and the **Hub** continue.
- **No schema change.** No new secret key. No persisted Teams-off flag.

## Testing Decisions

A good test asserts the launch commands and the resulting **Session** use (down, Teams client, in a **Call**, borrowed by a **MeetingStage**) through the Hub lifecycle. It does not render GPUI, launch Chromium, parse a Teams page, or write a token to a file.

The only seam is that lifecycle, with a recording process spawner and a fake probe. Prior art is the Hub controller tests that already record a Chromium command for a Teams **Session**, and the loopback **Session** tests that already distinguish a visible launch from a windowless one.

Cover at least: windowless start for each configured Teams **Account** on interactive open; `--check` and `--mcp` issuing no Teams launch; one **Account**'s start failure leaving the other launched; no window while loading; a sign-in window on `NeedsSignIn`, including after a connected **Session**; one windowless restart when that automatic window connects; Stop, a closed window, and an exited process staying down for the run and starting windowless on the next open; Settings keeping the window on a connected **Session**; the Chats/Calls start control hidden while connected and opening the window when down; a **Call** showing the window and restoring the previous mode; a **Call** during a borrow staying on the stage; a Teams meeting reusing the **Session** and restoring the previous mode on leave; the other **Account** left running; the Graph token installed only in the secret store while the **Session** runs.

## Out of Scope

- Microsoft Graph as the Teams chat path.
- A native WebRTC stack for Teams (ADR-0003).
- Embedding **Call** picture inside the **Hub** instead of the Teams window.
- Killing a leftover Chromium from an earlier run. A profile that is already locked fails that **Account** with status.
- A remembered «Teams off» switch.
- Restarting a **Session** that exited, inside the same run.
- Slack, Matrix, Talk, SIP, or calendar sync behavior beyond the existing Graph-token install.
- Changes to **Today**, Quiet Hours, or the command palette.

## Further Notes

- Decision: [ADR-0015](../../adr/0015-teams-session-without-a-window.md). Chat and borrow rules remain [ADR-0006](../../adr/0006-teams-session-for-chat-and-org-calls.md). Tokens on plain disk remain forbidden by [ADR-0004](../../adr/0004-multi-account-contexts-and-auth.md).
- Glossary: **Hub**, **Account**, **Session**, **Call**, **MeetingStage**, **Conversation**, **Context**. A Teams **Session** is the signed-in browser profile, not the window.
- Tickets `01`–`04` are done on `feat/teams-session-without-a-window`.
