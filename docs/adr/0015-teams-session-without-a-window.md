# The Teams Session Runs Without a Window

When the interactive **Hub** opens, each configured Teams **Account** starts its Chromium **Session** from the saved profile without a window. The window appears to sign in, to carry picture and sound for a **Call**, and while a **MeetingStage** borrows that **Session**. Slack, Matrix, and Talk stay on the OS keyring. Teams chat tokens stay in the page ([ADR-0004](0004-multi-account-contexts-and-auth.md), [ADR-0006](0006-teams-session-for-chat-and-org-calls.md)). The code still starts a Teams **Session** only from an explicit control.

## Considered Options

- **Manual launch as the only start**: rejected because chats stay stale until someone starts Chromium.
- **A keyring chat token, with Chromium only for sign-in**: rejected. ADR-0006 keeps Teams chat on the page because the MSAL cache is often encrypted and the token is often scoped to Teams rather than Graph chat.
- **A window for the whole Hub run**: rejected because a signed-in profile already keeps the **Session**. The window is for sign-in, a **Call**, or a borrowed **MeetingStage**.

## Consequences

- Only the interactive **Hub** starts these processes. `--mcp` and `--check` do not.
- One Chromium per Teams **Account**. One **Account** failing to start leaves the **Hub** and the other **Account** running, and the failure is status only.
- While the probe is still loading, the window stays closed. `NeedsSignIn` on a running **Session** opens the sign-in window, including when a connected **Session** later needs sign-in. After that window reaches `Connected`, that **Account** restarts once without a window.
- Stop, closing the window, or the process exiting on its own leaves that **Account** down for the rest of the run. The next **Hub** start tries again without a window. The **Hub** does not remember a switched-off Teams **Account**.
- Settings can still open the window on a connected **Session**. That window stays until Stop or the next **Hub** start. Chats and Calls show a start control only when the **Session** is down or needs sign-in, and that control opens the window.
- A **Call** on the Teams client shows the window, then restores the mode from before the **Call**. Teams Personal is the exception (changed 2026-12-09): its **Call** lives in the windowless page that rang or placed it, a restart with a window ends that **Call**, and sound plays without a window. A Personal **Call** therefore keeps the windowless **Session**; a Personal video **Call** has no picture until a later decision. Since 2026-12-30 the engine has the Personal **Call**, with its picture in the **Hub**; the page is the fallback. A **Call** during a borrowed **MeetingStage** stays on that stage (ADR-0006). A Teams meeting shows the same **Session** on the meeting URL, and leaving restores the mode from before the borrow.
- The running **Session** still places the runtime Graph token for the calendar into the OS keyring.
