# Passphrase-Sealed Hub Backup

A **HubBackup** is a named copy of the **Hub** configuration, its secrets, and each Teams **Account**'s Chromium **Session** profile, so an import can restore **Account**s on this or another machine. Calendar, mail, chat, and **DraftProposal** history stay outside it and come back through sync. The file is sealed with a passphrase chosen at creation. The live **Session** still reads secrets only from the OS keyring, and Teams tokens still never land in plain `config.toml` or logs ([ADR-0004](0004-multi-account-contexts-and-auth.md)). A secret-free copy would force every credential to be entered again. A plaintext file with secrets would break the zero-token rule.

## Considered Options

- **Configuration only, secrets left behind**: rejected because the reason to carry secrets is a restore that reconnects **Account**s.
- **Plaintext file containing secrets**: rejected. ADR-0004 forbids Teams cookies, MSAL tokens, and Graph tokens on plain disk, and the same bar applies to the other providers' secrets.

## Consequences

- A forgotten passphrase makes that **HubBackup** unreadable. There is no second key.
- Import replaces the current **Hub** configuration and its secrets after an explicit confirmation.
- Creating, listing, and deleting **HubBackup**s does not change the running keyring until an import succeeds.
- The Teams profile is inside the sealed copy because that profile is the Teams secret ([ADR-0004](0004-multi-account-contexts-and-auth.md)). A keyring-only copy would leave Teams signed out after import.
- Creating a **HubBackup** pauses each running Teams **Session**, copies the profile, and starts that same **Session** again without a window. The pause is not Stop ([ADR-0015](0015-teams-session-without-a-window.md)), so the **Account** stays in play for the rest of the run.
- A successful import starts **Session**s for the imported **Account**s the way a fresh **Hub** open does. A wrong passphrase leaves the running **Session**s untouched.
