# 05: HubBackup import

**What to build:** The user imports a **HubBackup** from the list or from a file they pick. Import asks for the passphrase once. A wrong passphrase, or a file that is not a **HubBackup**, changes nothing, including running **Session**s. A successful unseal asks for confirmation and names the **Account**s that will disappear. Cancelling that confirmation leaves the running **Hub** as it was. Confirming replaces the Hub configuration, the keyring secrets, and the Teams profiles entirely, then starts **Session**s for the imported **Account**s the way a fresh interactive **Hub** open does. A signed-in Teams profile comes back without a window. There is no second key for a forgotten passphrase.

**Blocked by:** 04: HubBackup create

**Status:** ready-for-agent

- [ ] Import opens a list entry or a chosen file and asks for the passphrase once.
- [ ] A wrong passphrase leaves configuration, keyring, profiles, and running **Session**s unchanged.
- [ ] A file that is not a **HubBackup** leaves the **Hub** unchanged.
- [ ] Confirmation names the **Account**s the replacement will drop.
- [ ] Cancelling confirmation writes nothing.
- [ ] A confirmed import leaves only the backup's **Account**s, secrets, and Teams profiles.
- [ ] After a confirmed import, **Session**s start as they would on a fresh **Hub** open, with Teams windowless when the profile is signed in.
