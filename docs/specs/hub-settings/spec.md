# Feature Spec: Hub Settings

**Status:** ready-for-agent

## Problem Statement

**Settings** is one long form. Connecting an **Account** sits on the same page as Hub preferences and **Babelfish**, under a heading about calendars. There is no section navigation and no search. Visible copy mixes German, English, and developer jargon. The **Hub** has no **InterfaceLanguage**, so the same window cannot be English on one machine and German on another. There is no **HubBackup**: moving to another machine means entering every secret again, and Teams stays signed out because its secret is the **Session** profile, not a keyring entry.

## Solution

**Settings** becomes four areas in the existing dark Hub with the gold accent: **Account**s, Hub, **Babelfish**, and **HubBackup** (ADR-0016). The left column holds the areas and one search field. The right column shows the selected area. One **InterfaceLanguage**, German in Swiss spelling or English, applies to every visible Hub string. A **HubBackup** is a named, passphrase-sealed copy of the Hub configuration, the OS-keyring secrets, and each Teams **Account**'s **Session** profile. Import replaces the running Hub after confirmation and starts **Session**s the way a fresh open does.

## User Stories

1. As a user, I want **Settings** to open on four areas — **Account**s, Hub, **Babelfish**, and **HubBackup** — so that connecting an **Account** is separate from preferences and from backup.
2. As a user, I want the areas listed on the left and the chosen area on the right, so that I always know where I am.
3. As a user, I want that layout to keep the Hub's current dark surfaces and gold accent, so that **Settings** looks like the rest of the **Hub**.
4. As a user, I want **Account**s to hold the existing connect and remove flows, so that I do not learn a second way to add Teams, calendars, mail, chat, SIP, or a plugin.
5. As a user, I want removing an **Account** to keep today's effect, including its keyring secret, so that disconnect still means the **Account** is gone.
6. As a user, I want the Hub area to hold the default calendars per **Context**, quiet hours per **Context**, the Jitsi base URL, and the **InterfaceLanguage**, so that Hub-wide preferences have one place.
7. As a user, I want the **Babelfish** area to hold the existing opt-in, Ollama URL, model, and translate-default controls, so that **Babelfish** stays opt-in and draft-only (ADR-0013).
8. As a user, I want the **HubBackup** area to list named backups, so that create, delete, save-aside, and import happen in one place.
9. As a user, I want one search field above the areas, so that I can find a setting without opening every area.
10. As a user, I want the search to match area names and field labels in the active **InterfaceLanguage**, so that I search the words I see.
11. As a user, I want an empty search to leave the selected area on the right, so that browsing and searching stay distinct.
12. As a user, I want several matches to appear as a list, so that the **Hub** does not jump to the first hit on its own.
13. As a user, I want choosing a hit to open its area and show that field, even when the area was closed, so that the hit is reachable in one step.
14. As a user, I want no matches to say that nothing was found, so that an empty list is visible.
15. As a user, I want the search to follow a language change, so that a German query is not stuck matching English labels.
16. As a user, I want exactly one **InterfaceLanguage** on screen at a time, so that labels are not doubled in German and English.
17. As a user, I want that language to cover every visible Hub string, including Calendar, Chats, Calls, **Today**, **Settings**, empty states, and errors I can see, so that the switch is honest.
18. As a user, I want German to use Swiss spelling («ss», «…», dates like `09.10.2026`), so that German matches the Hub's locale.
19. As a user, I want product names to stay as they are in both languages (CalDAV, IMAP, Teams, Ollama, **Babelfish**), so that the name of a product is not translated.
20. As a user, I want developer jargon out of the visible copy, so that quiet hours, sealed backups, and Teams sessions are described in the active language.
21. As a user, I want the first launch to choose German when the system language code starts with `de` (`de`, `de-CH`, `de-DE`, `de-AT`), so that a German system opens in German.
22. As a user, I want the first launch to choose English for every other system language code, so that an unset Hub has a single fallback.
23. As a user, I want a choice I make in the Hub area to be saved and to win over the system language on the next launch, so that I can run the **Hub** in English on a German system.
24. As a user, I want clearing that saved choice to be unnecessary for normal use, so that the system rule applies only while I have never chosen.
25. As a user, I want a language change to apply immediately, so that I do not restart the **Hub** to read the other language.
26. As a user, I want the area names in German to be Accounts, Hub, Babelfish, and Sicherung, so that the backup area has a German name.
27. As a user, I want the area names in English to be Accounts, Hub, Babelfish, and Backup, so that the same four areas read in English.
28. As a user, I want to create a **HubBackup** by giving a name and a passphrase, entered twice, so that a sealed copy exists in the list.
29. As a user, I want a second create with the same name to be refused and the existing **HubBackup** to stay, so that create does not overwrite.
30. As a user, I want an empty name, an empty passphrase, or two passphrases that differ to be refused, so that a **HubBackup** always has a name and one passphrase.
31. As a user, I want a failed create to leave the list unchanged, so that a half-written backup never appears.
32. As a user, I want create to pause each running Teams **Session**, copy its profile, and start that same **Session** again without a window, so that the copy is of a quiet profile and Teams stays up for this run.
33. As a user, I want that pause to be distinct from Stop, so that Teams does not stay down for the rest of the run (ADR-0015).
34. As a user, I want create with no Teams **Account** to skip that pause, so that a Hub without Teams still gets a **HubBackup**.
35. As a user, I want the sealed copy to contain the Hub configuration, the keyring secrets, and each Teams **Session** profile, so that another machine can reconnect **Account**s, including Teams.
36. As a user, I want calendar entries, mail, chats, and **DraftProposal**s left out of the **HubBackup**, so that the next sync refills them.
37. As a user, I want a plugin **Account** to keep its command path in the **HubBackup** and not the program itself, so that the backup stays a configuration copy.
38. As a user, I want the file on disk to be unreadable without the passphrase, so that Teams tokens and other secrets never sit in plain config or logs (ADR-0004, ADR-0016).
39. As a user, I want the running **Hub** to keep reading secrets from the OS keyring until an import succeeds, so that listing or creating a backup does not switch the live **Session** over to the file.
40. As a user, I want to delete one named **HubBackup** and leave the others, so that removal is per entry.
41. As a user, I want to save a listed **HubBackup** to a place I choose, so that I can carry the same sealed file to another machine.
42. As a user, I want that save to keep the list entry, so that saving a copy is not a delete.
43. As a user, I want to import a list entry or a file I pick, so that a backup from this Hub or from another machine both work.
44. As a user, I want import to ask for the passphrase once, so that I unlock that one file.
45. As a user, I want a wrong passphrase, or a file that is not a **HubBackup**, to change nothing, including running **Session**s, so that a mistake is safe.
46. As a user, I want a successful import to ask me to confirm first, naming the **Account**s that will disappear, so that I see the replacement before it happens.
47. As a user, I want a confirmed import to replace the Hub configuration, the keyring secrets, and the Teams profiles entirely, so that a backup with only Google leaves only Google.
48. As a user, I want a confirmed import to start **Session**s for the imported **Account**s the way a fresh **Hub** open does, so that a signed-in Teams profile comes back without a window and other **Account**s are connected.
49. As a user, I want cancelling the confirmation to leave the running Hub as it was, so that I can back out.
50. As a user, I want a forgotten passphrase to have no second key, so that the seal is the only way in.

## Implementation Decisions

- **ADR-0016** and the glossary terms **Settings**, **InterfaceLanguage**, and **HubBackup**. ADR-0004 still forbids secrets in plain config and logs. ADR-0015 still defines Stop; the backup pause is a different transition.
- **One module, the Hub controller.** It exposes the **Settings** model: the four areas, the selected area, the search query, and the hit list (area plus field). It exposes **InterfaceLanguage** resolution and the visible-string catalog. It exposes **HubBackup** create, list, delete, save-aside, and import. The GPUI shell renders that model in two columns and does not decide search matches, language fallback, or backup rules.
- **Account** connect and remove stay the current controller flows, grouped under the **Account**s area. Hub preferences stay the current quiet-hour, default-calendar, and Jitsi fields, plus **InterfaceLanguage**, under the Hub area. **Babelfish** fields stay the current opt-in, URL, model, and translate default under the **Babelfish** area.
- **InterfaceLanguage** is German or English. Absence of a saved choice means: German when the system language code starts with `de`, English otherwise. A saved choice overrides the system on later launches. Changing it updates the catalog immediately. Old Hub configuration without the field still loads.
- **Catalog** holds every user-visible Hub string in both languages. German uses Swiss spelling. Product names are shared. Logs and other non-visible diagnostics stay out of the catalog. Search compares the query to area names and field labels in the active language only, without regard to case. The shell shows the field the chosen hit names.
- **HubBackup payload**, before sealing, is the Hub configuration, the secrets currently in the OS keyring for configured **Account**s, and the Chromium profile directory of each Teams **Account**. It excludes calendar, mail, chat, and **DraftProposal** stores. A plugin **Account** contributes its command path only.
- **Seal.** A memory-hard passphrase KDF (Argon2id) derives a key. AES-256-GCM seals the payload. The stored bytes are not a readable configuration document. Create asks for the passphrase twice and stores nothing unless the name is non-empty, the passphrase is non-empty, the two entries match, and the name is not already in the list. There is no recovery key.
- **Create and Teams.** Create pauses each running Teams **Session**, copies the profile into the payload, seals the file, and starts that same **Session** again without a window. The pause does not record Stop, so the **Account** is still wanted for this run. No Teams **Account** means no pause. Any failure before the list entry exists resumes a paused **Session** and adds nothing to the list.
- **List and save-aside.** The list lives with the Hub's own data. Save-aside writes the same sealed bytes to a caller-chosen path and leaves the list entry in place. Delete removes one entry.
- **Import.** The controller opens a list entry or a caller-chosen file, unseals it with one passphrase, and on failure leaves configuration, keyring, profiles, and **Session**s as they were. On success it reports the **Account**s that the replacement will drop. Confirmation replaces configuration, keyring secrets, and Teams profiles, then starts **Session**s for the imported **Account**s with the same rules as a fresh interactive **Hub** open. Cancelling confirmation writes nothing. Until that confirmation commits, live secret reads stay on the OS keyring.
- **No schema for calendar, mail, or chat.** The only configuration addition is the optional saved **InterfaceLanguage**.

## Testing Decisions

A good test asserts what the Hub controller returns and how configuration, keyring, **Session**s, and the **Settings** model change. It does not render GPUI, does not launch Chromium, and does not treat a crypto helper as a second public seam. A sealed file is checked by behavior: the wrong passphrase leaves the Hub untouched, and the stored bytes do not contain a secret in the clear.

The only seam is the Hub controller, exercised with fakes, an in-memory secret store, stand-in Teams profile directories, and a caller-supplied system language code, the same way **Babelfish** settings, **Account** removal, and **Today** are already tested.

Cover at least: four areas and which fields each area owns; search hits across areas, empty query, no hits, and choosing a hit in a closed area; first-launch language for a `de` code, a `de-CH` code, and a non-`de` code; a saved choice beating the system code on the next resolve; catalog strings for the rail and for **Settings** in both languages, including Swiss spelling in German; create with a matching passphrase twice; refusal on empty name, empty passphrase, mismatched passphrase, and duplicate name; a failed create adding no entry and resuming a paused Teams **Session**; a successful create pausing Teams, sealing secrets and the profile, and starting the **Session** again without Stop; save-aside keeping the list entry; delete of one name only; import of a list entry and of an outside file; wrong passphrase and a non-backup file changing nothing; confirmation naming **Account**s that will disappear; a confirmed import leaving only the backup's **Account**s and starting their **Session**s as a fresh open would; cancel leaving the previous **Account**s in place.

Shell copy and the two columns follow the controller model. They are not a second automated seam.

## Out of Scope

- A second visual theme, a light theme, or a layout other than the two columns.
- Merging a **HubBackup** into the current Hub instead of replacing it.
- A recovery key, a passphrase hint, or a way to open a **HubBackup** without its passphrase.
- Putting calendar entries, mail, chats, **DraftProposal**s, or plugin binaries inside a **HubBackup**.
- Translating logs or other text the user does not see.
- Changing quiet-hour rules, **Babelfish** draft-only behavior, provider connect rules, or what Stop means for a Teams **Session**.
- A GPUI render test or a standalone crypto module as a public test seam.

## Further Notes

- Glossary: **Settings**, **InterfaceLanguage**, **HubBackup**, **Hub**, **Account**, **Session**, **Context**, **Babelfish**, **DraftProposal**.
- ADR-0016 is the backup decision. ADR-0004 is why the file is sealed. ADR-0015 is why the profile copy must not use Stop.
- Tickets are not cut yet. `/to-tickets` slices this spec.
