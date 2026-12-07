# 03: Person hits open

**What to build:** A typed query also finds a cached **Person** and opens the existing person card. The row sits after **Channel**s, shows the name and every email, or the phone numbers when there is no email, and carries the Person badge. Enter clears the **Personen** search and opens that card, including the mail history the card already shows. It does not place a **Call** or send. A Direct **Conversation** and a **Person** who share an email stay two rows. The prompt and the empty sentence then name chats, channels, people, and events. Failure leaves the current section and the filters alone.

**Blocked by:** 01

**Touches:** `crates/xbabel-app/src/controller/palette.rs`, `crates/xbabel-app/src/controller/mod.rs`, `crates/xbabel-app/src/ui_palette.rs`

**Status:** ready-for-agent

- [ ] A typed query on the **Hub** adds **Person**s the **Personen** list would show for the active **Context**, after **Channel**s and before commands, at most eight. The same name stays two **Person**s when the emails differ. A **DirectoryPerson**, **MailMessage**, **NewsItem**, or **DraftProposal** is not a row. Typing does not call a **Provider**. **Conversation**, **Channel**, and **UnifiedEvent** hits stay as the earlier tickets left them.
- [ ] The **Hub** matches a **Person** on name, every email, and every phone, with the same word rule: whitespace splits words, punctuation stays, capitals are ignored, and umlauts are not folded. Every word must occur in some field, so `meier firma` matches a name and an email together. A phone matches only the stored form, so `079` does not match `+4179…`. Rank is the best field against the whole query: equal, then prefix, then contains. The same rank is name, then email.
- [ ] Choosing a visible **Person** on the **Hub** opens the existing person card, including that card's **MailMessage** history, and only then switches to **Personen** and clears the **Personen** search so the cached row is listed and that search's **DirectoryPerson** hits go away. Other sections keep their filters and triage. The palette closes. The choice does not place a **Call**, send, or start composing. An active **Call** keeps running. A Direct row and the **Person** row for the same email both remain, with the **Conversation** first.
- [ ] When the **Person** is no longer in the active **Context**, the **Hub** stays in the current section, keeps every list filter including the **Personen** search, and uses the not-visible sentence from ticket 01.
- [ ] `ui_palette.rs` renders the **Person** name, the emails or the phones when there is no email, and the badge Person, in the active **InterfaceLanguage**. `main.rs` still opens this palette on `Ctrl+K` and runs the selected row. The prompt reads «Chats, Kanäle, Personen, Termine oder Befehl…» or "Chats, channels, people, events, or a command…". The empty sentence stays «Nichts Passendes im Cache für diesen Kontext.» or "Nothing matching in the cache for this context."
- [ ] Headless test on `HubController` for search and execute. The shell test drives `ui_palette.rs` through the palette `main.rs` already mounts. The test does not open a live **Provider**.
