# 04: Password prompt and waiting for the host

**What to build:** A password-locked room asks for its password in the **Hub** and joins natively once it is entered. A wrong password asks again and does not fall back; cancelling ends the attempt. A meet.jit.si room whose host has not arrived shows «Warten auf Gastgeber» and retries by itself until the host is there or the user cancels. Neither case opens the **MeetingStage**.

**Blocked by:** 03

**Touches:** `crates/xbabel-jitsi/`, `crates/xbabel-app/src/controller/stage.rs`, `crates/xbabel-app/src/ui_call_cockpit/mod.rs`, `crates/xbabel-app/src/main.rs`

**Status:** ready-for-agent

- [ ] **Provider** `xbabel-jitsi`: a join with a password sends `<password>` in the MUC join presence; against the scripted peer it joins a locked room, and a wrong password reports `PasswordRequired` again.
- [ ] **Hub**: `PasswordRequired` puts the attempt into a password-prompt state instead of opening the **MeetingStage**; submitting retries natively with that password, a wrong one prompts again, and cancelling leaves no live **Call** and no **MeetingStage**.
- [ ] **Hub**: `WaitingForHost` shows the waiting state and retries on an interval until the join succeeds or the user cancels; the **MeetingStage** stays inactive.
- [ ] `ui_call_cockpit/mod.rs` renders the password field and the waiting state from the **Hub**, with bilingual catalog labels; `main.rs` wires submit and cancel. The password is held in memory only.
