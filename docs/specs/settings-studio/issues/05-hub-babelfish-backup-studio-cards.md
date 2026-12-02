# 05: Hub, Babelfish & HubBackup studio cards

**What to build:** The Hub, **Babelfish**, and **HubBackup** areas of **Settings** use the same spacious two-column studio cards as the **Account**s detail pane: **InterfaceLanguage** control, Jitsi base URL, **Work** / **Personal** quiet hours and default **CalendarSource** pickers, a single **Babelfish** save surface (no three competing gold buttons), and **HubBackup** seal form plus structured restore / save-aside / import / delete list. At most one filled gold commit button appears on the front surface (ADR-0017), and every new label lives in both **InterfaceLanguage**s.

**Blocked by:** 01: App frame, clean rail & full stage

**Status:** ready-for-agent

- [ ] **Hub** area of **Settings** renders studio cards for **InterfaceLanguage**, Jitsi base URL, quiet hours, and default **CalendarSource**s per **Context**.
- [ ] **Babelfish** area of **Settings** exposes opt-in, Ollama endpoint, model, and translation default with at most one filled gold save on the front surface.
- [ ] **HubBackup** area of **Settings** exposes the seal form and the structured list of existing **HubBackup**s (restore, save-aside, import, delete) with at most one filled gold button on the front surface.
- [ ] New visible labels and status sentences for these areas exist in both **InterfaceLanguage**s (Swiss German spelling and English).
