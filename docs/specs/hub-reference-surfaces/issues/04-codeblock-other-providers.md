# 04: CodeBlock on the other Providers

**What to build:** Matrix, Slack, Nextcloud Talk, and the IPC plugin pass message bodies through the same split as Teams. A fence becomes a **CodeBlock**. The words around it stay the message text. A message with no code stays ordinary text.

**Blocked by:** 03: CodeBlock from Teams

**Touches:** `crates/xbabel-matrix/src/lib.rs`, `crates/xbabel-slack/src/lib.rs`, `crates/xbabel-talk/src/lib.rs`, `crates/xbabel-plugin/src/lib.rs`

**Status:** ready-for-agent

- [ ] Matrix calls the split. A fenced body becomes a **CodeBlock** and the surrounding words stay the message text. A plain body gains no **CodeBlock**.
- [ ] Slack calls the split, with the same two outcomes.
- [ ] Nextcloud Talk calls the split, with the same two outcomes.
- [ ] The IPC plugin calls the split, with the same two outcomes.
- [ ] Headless test on Matrix, on Slack, on Nextcloud Talk, and on the IPC plugin. This slice does not add a **Hub** seam.
