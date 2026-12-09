# 05: A switched-off Google API reads as a sentence with a link

**What to build:** When the user's own Google Cloud project has the People API or the Gmail API switched off, Google refuses with «service disabled». The source in **Settings** then shows a sentence that names that API and links the page that switches it on, in `Deutsch CH` and `English`. Every other Google or Graph error keeps its current copy.

**Blocked by:** 02

**Touches:** `crates/xbabel-mail/src/google.rs`, `crates/xbabel-mail/src/sync.rs`, `crates/xbabel-app/src/controller/interface_language/copy_google.rs`, `crates/xbabel-app/src/controller/interface_language/copy_hub_2.rs`

**Status:** ready-for-agent

- [ ] **Provider** (`xbabel-mail`): against an HTTP double, the Google People adapter turns Google's «service disabled» refusal into the disabled-API error that names the People API and carries the activation link Google returned.
- [ ] **Provider** (`xbabel-mail`): the Gmail adapter does the same for the Gmail API.
- [ ] **Provider** (`xbabel-mail`): any other 403 or HTTP error from either adapter keeps its current error.
- [ ] The **Hub** shows a Google People or Gmail source that failed this way with a sentence naming the API and the link, in `Deutsch CH` and in `English`, not a raw HTTP status.
- [ ] Headless test on `HubController` for the **Hub** checkbox above.
