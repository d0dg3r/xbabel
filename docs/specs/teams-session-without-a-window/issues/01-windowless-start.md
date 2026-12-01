# 01: Windowless start

**What to build:** Opening the interactive **Hub** starts a windowless **Session** for every configured Teams **Account**. `--check` and `--mcp` start none. One **Account** failing to start leaves the **Hub** and the other **Account** running, and the failure is status only. Slack, Matrix, and Talk still restore from the OS keyring with no browser. A running Teams **Session** still places the calendar Graph token in the OS keyring and writes no Teams token to a plain file.

**Blocked by:** None (can start immediately)

**Status:** done

- [x] Interactive open starts one windowless **Session** per configured Teams **Account**.
- [x] `--check` and `--mcp` issue no Teams launch.
- [x] One **Account**'s start failure is status only, and the other **Account** still starts.
- [x] Slack, Matrix, and Talk attach without launching Chromium.
- [x] The Graph token is stored only in the secret store while that **Session** runs.
