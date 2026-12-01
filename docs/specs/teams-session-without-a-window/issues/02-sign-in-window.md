# 02: Sign-in window

**What to build:** While the probe is still loading, the window stays closed and Chats and Calls offer no start control. A running **Session** that needs sign-in opens the sign-in window by itself, including when it had already been connected. Once that automatic window is connected, the **Account** restarts once without a window. The same sign-in does not open and close the window in a loop.

**Blocked by:** 01: Windowless start

**Status:** ready-for-agent

- [ ] A loading probe opens no window and shows no Chats or Calls start control.
- [ ] `NeedsSignIn` on a running **Session** opens the sign-in window, including after the **Session** was connected.
- [ ] That automatic window restarts the **Account** once without a window when the probe becomes connected.
- [ ] The same sign-in does not cycle the window.
