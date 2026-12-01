# 04: HubBackup create

**What to build:** From the **HubBackup** area the user creates a named, passphrase-sealed **HubBackup**. The passphrase is entered twice. An empty name, an empty passphrase, two passphrases that differ, or a name already in the list is refused, and the existing entry stays. The sealed copy holds the Hub configuration, the OS-keyring secrets, and each Teams **Account**'s **Session** profile. Calendar entries, mail, chats, and **DraftProposal**s stay out. A plugin **Account** contributes its command path only. Create pauses each running Teams **Session**, copies the profile, and starts that same **Session** again without a window. The pause is not Stop, so the **Account** stays in play for this run. With no Teams **Account**, create skips the pause. A failed create adds no list entry and resumes any paused **Session**. The stored bytes are not a readable configuration document and do not contain a secret in the clear. The running **Hub** keeps reading secrets from the OS keyring. Delete removes one named entry and leaves the others. Saving an entry to a chosen place keeps the list entry.

**Blocked by:** 02: Settings areas

**Status:** ready-for-agent

- [ ] Create with a name and a passphrase entered twice adds one sealed **HubBackup** to the list.
- [ ] Empty name, empty passphrase, mismatched passphrase, and a duplicate name are refused without changing the list.
- [ ] The sealed payload includes configuration, keyring secrets, and Teams **Session** profiles, and excludes calendar, mail, chat, and **DraftProposal** history.
- [ ] A plugin **Account** is stored as its command path only.
- [ ] The stored bytes do not contain a secret in the clear, and live secret reads stay on the OS keyring.
- [ ] Create pauses a running Teams **Session**, then starts it again without a window, and does not record Stop.
- [ ] A failed create adds no entry and resumes a paused Teams **Session**.
- [ ] Delete removes only the named entry.
- [ ] Saving a copy to a chosen place leaves the list entry in place.
