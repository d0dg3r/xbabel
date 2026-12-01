# 03: Down for the run

**What to build:** Stop, closing the Chromium window, or the process exiting on its own leaves that **Account** down for the rest of the run. The next interactive **Hub** open tries a windowless **Session** again. The **Hub** does not remember a switched-off Teams **Account**. Chats and Calls show a start control only when the **Session** is down or needs sign-in, and that control opens the window. Settings can open the window on a connected **Session**, and that window stays until Stop or the next **Hub** start.

**Blocked by:** 02: Sign-in window

**Status:** ready-for-agent

- [ ] Stop, a closed window, and a process that exits on its own leave the **Account** down for the rest of the run.
- [ ] The next interactive open starts that **Account** without a window again.
- [ ] No config flag remembers a switched-off Teams **Account**.
- [ ] The Chats and Calls start control appears only when the **Session** is down or needs sign-in, and it opens the window.
- [ ] A window opened from Settings on a connected **Session** stays until Stop or the next **Hub** start.
