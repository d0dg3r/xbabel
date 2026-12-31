# xbabel screenshot profile

An isolated, seeded profile for screenshots of xbabel. It never uses the real profile, real
accounts, real secrets, or the network. All data is made up (example.com / example.org,
+41 79 000 00 0x).

## Layout

| Path | What |
|------|------|
| `seeder/` | workspace member `xbabel-screenshot-seeder` (library + bin). It builds against `crates/xbabel-{core,store}` of this checkout and writes through the real store API: `save_config`, `SqliteHubStore` (`HubStore`, `DraftStore`, `NewsStore`), `AvatarCache`, `OsKeyringSecretStore`. Its tests seed a temporary profile and read it back; `./scripts/quality-gate.sh` runs them. |
| `target/` | cargo target dir of `lib/build.sh` unless `CARGO_TARGET_DIR` is set, and always for a build with a feature (`screenshot-fixtures`); the app binary is `target/debug/xbabel-app` |
| `lib/build.sh` | builds `xbabel-app` or the seeder from this checkout (`cargo build --locked`) under the repo's cargo lock; `lib/build.sh xbabel-app screenshot-fixtures` builds the dev fixtures into `target/` only |
| `seed-assets/avatars/` | made-up silhouette PNGs (`lib/make-avatars.sh`) |
| `lib/jail.sh` | namespace jail (see Isolation) |
| `lib/headless-capture.sh` | runs inside the jail: headless sway, the Hub, `grim`, `oxipng` (see README pictures) |
| `lib/fake_dav.py` | loopback-only CardDAV / CalDAV / ICS / RSS stand-in inside the jail |
| `profile/{config,data,cache,runtime,dav}` | the profile (XDG dirs, private keyring, fake DAV data) |
| `screenshots/` | captured PNGs (ignored by git) |

## Commands

```bash
./reseed.sh                       # wipe profile/ and seed it again in German (runs inside the jail)
./reseed.sh en                    # same, with English content
./run.sh de                       # start the app in German (seeds German first if profile/ is empty)
./run.sh en                       # English UI (seeds English first if profile/ is empty)
XBABEL_LAUNCH=chats ./run.sh en      # write the launch section into the config; a fresh start
                                     # opens Today all the same, so use XBABEL_SCREEN
XBABEL_SCREEN=calendar-month ./run.sh de   # open straight in a named screen state (list below)
./stop.sh                         # kill the jail (app, headless Chromium, dbus, keyring, fake_dav)
../../scripts/dev/readme-screenshots.sh   # make the README pictures (below)
```

The seed language is the first argument of `reseed.sh`: `de` (the default, the same seed as
without an argument) or `en`. `run.sh de|en` passes its language on when it seeds an empty
profile; an existing profile keeps the language it was seeded in, so switch with
`./reseed.sh en` (or `de`) first. Both seeds have the same shape: the same ids, counts, phone
numbers (`+41 79 000 00 0x`), `example.com` / `example.org` addresses and time zone
`Europe/Zurich`. Only names and texts differ.

`run.sh` writes `interface_language = "German"|"English"` into the profile config. Closing
the window only hides xbabel to the tray, so use `./stop.sh`.

`run.sh` builds `xbabel-app` from this checkout before it starts (a no-op when nothing
changed); `XBABEL_APP=<path>` uses an already built binary instead. If a crate under
`xbabel-core` or `xbabel-store` changed, run `./reseed.sh` afterwards. Everything generated
(`profile/`, `target/`, `screenshots/`, `seed-assets/`, `*.log`) is ignored by git.

## Screen states (`XBABEL_SCREEN`)

`run.sh` passes `XBABEL_SCREEN=<name>` into the jail. At startup the app puts the Hub into
that state through the same `HubController` methods a click uses. The state is not stored:
`launch_section` and every other config value stay as they are, and the next start without the
variable is a normal start. An unknown name is ignored and logged once on stderr
(`xbabel-screen-state unknown <name>`).

| Name | Opens |
|------|-------|
| `calendar-day` | Calendar, Day view |
| `calendar-month` | Calendar, Month view |
| `calendar-agenda` | Calendar, Agenda view |
| `new-chat` | Chats with the new-chat card open |
| `personen` | The Personen list |
| `personen-form` | Personen with `UserPlus` open (the form while an address book is on) |
| `personen-hint` | Personen with `UserPlus` open (the hint needs both address books off, see below) |
| `drafts-preview` | Drafts with the first draft selected in the preview |
| `settings-accounts` | Settings → Accounts |
| `settings-devices` | Settings → Geräte / Devices |
| `settings-notifications` | Settings → Benachrichtigungen / Notifications |
| `settings-startup` | Settings → Start / Startup |
| `settings-sync` | Settings → Sync |
| `settings-news-feeds` | Settings → News-Feeds |
| `settings-hub` | Settings → Hub |
| `settings-babelfish` | Settings → Babelfish |
| `settings-transcription` | Settings → Transkription / Transcription |
| `settings-hub-backup` | Settings → HubBackup |

Only a build with the dev fixtures (`lib/build.sh xbabel-app screenshot-fixtures`) knows these;
any other build logs them as unknown and ignores them:

| Name | Opens |
|------|-------|
| `calendar-week` | Calendar, Week view, with the calendar clock pinned to 12:00 of today (Hub time zone): the now line sits at noon and the grid opens at the same hour every run |
| `chat-open` | Chats with the fixture Direct Conversation with Anna open, Inspector open |
| `today-stream` | the same Conversation opened from Today, beside the companion |
| `chat-cards` | the same Conversation with 60 cards and code blocks, for the frame probe |
| `call-cockpit` | a connected 1:1 Call with Anna (fixture Call Provider), Calendar widget docked |
| `call-load` | the `call-cockpit` Call with synthetic camera and screen-share load (`scripts/dev/frame-budget.sh --call`) |
| `palette` | Command palette open with the query «Anna» (the fixture contact) and its hits |

Example: `XBABEL_SCREEN=settings-sync ./run.sh en`.

## Isolation

`lib/jail.sh` sets up these layers:

1. `unshare --user --map-root-user --net --mount --pid --fork --mount-proc`. The jail has its
   own network namespace whose only interface is `lo`, plus its own mount and PID namespaces.
   When PID 1 of the jail dies, everything inside dies with it.
2. As namespace root it does the following:
   - brings `lo` up;
   - mounts tmpfs over `/run/systemd/resolve`, so the host resolver socket is gone and DNS fails;
   - mounts tmpfs over `~/.config/xbabel`, `~/.local/share/xbabel`, `~/.cache/xbabel` and
     `~/.local/share/keyrings`;
   - bind-mounts only the Wayland socket into `profile/runtime/wayland-0` (not with
     `JAIL_HEADLESS=1`, see README pictures);
   - mounts `profile/runtime` over `/run/user/<uid>`. That keeps socket paths short (a deep
     checkout would pass the 108-byte unix socket limit) and hides the real session bus, the
     real gnome-keyring control socket and PipeWire.
3. A nested user namespace maps back to the normal uid. `XDG_CONFIG_HOME`, `XDG_DATA_HOME`,
   `XDG_CACHE_HOME` and `XDG_RUNTIME_DIR` point into `profile/`. `DISPLAY` and the proxy
   variables are unset.
4. `dbus-run-session` provides a private session bus. A private `gnome-keyring-daemon`
   (unlock password `seed-keyring-password`) stores its files in `profile/data/keyrings`.
   The app's `OsKeyringSecretStore` (Secret Service) can only reach this keyring. The seeded
   secret ids also start with `seed-` (for example `carddav:seed-carddav-work:seed-book-work`),
   so they could not collide with real entries either way.
5. `fake_dav.py` listens on `127.0.0.1:8765` inside the jail. The seeded CardDAV, CalDAV, ICS
   and RSS sources point there, so the app's real provider code syncs without errors and
   without a network.

The check run during setup, inside the jail, gave these results: `ip link` lists only `lo`;
`curl https://example.com` fails to resolve (exit 6); `curl http://<public IP literal>` cannot connect
(exit 7); `/run/user/1000` is an empty tmpfs; `~/.config/xbabel` and `~/.local/share/keyrings`
are empty; `DBUS_SESSION_BUS_ADDRESS` is a private `/tmp/dbus-*` socket. The seeder refuses to
run unless the XDG dirs are inside `profile/` and the bus is not `/run/user/...`.

Teams Org starts a headless Chromium with `--user-data-dir` under `profile/data/xbabel/profiles`.
It runs inside the jail, has no network and dies with `./stop.sh`.

## What is seeded

German seed (`de`, default); the English names follow in the next section.

- **Accounts**:
  - Beispiel AG (Teams Org, Work)
  - Matrix privat (Personal; no token, so no provider attaches)
  - CardDAV, CalDAV and ICS accounts
  - Bürotelefon (SIP endpoint, Work; the app's SIP registrar is the in-process fake)
- **AddressBookSources**: «Kontakte Arbeit» (Work) and «Kontakte privat» (Personal). Both are
  CardDAV, enabled and writable, and served by the fake server.
- **Persons**: Anna Beispiel, Ben Muster, Clara Exempel, David Probst, Eva Fiktiv, Felix
  Platzhalter and Greta Muster, each with a mail and a phone. All except David have a
  silhouette avatar. Hanna Demo is a local save from the directory (mail only).
- **CalendarSources**:
  - Arbeit `#4F8BE8` (CalDAV, writable)
  - Privat `#3FB37F` (CalDAV, writable)
  - Abfallkalender `#D4A84B` (ICS, read-only)
- **UnifiedEvents**: 11 this week, in SQLite:
  - two Jitsi meeting links and one Teams meeting link;
  - RSVP states Accepted, Tentative and NeedsAction;
  - one read-only all-day event (Papiersammlung);
  - events with locations.
- **Conversations**:
  - Teams: Directs with Anna, Ben and Clara (with presence); group «Projekt Nordlicht»; a
    nameless group; meeting chat «Sprint-Review».
  - Matrix: Directs with Eva and Felix; group «Familie».
  - Unread counts and latest lines on all of them.
- **Channels**: Allgemein, Entwicklung, Ankündigungen.
- **Call history**: outgoing, incoming and missed, from Teams and SIP.
- **SpeedDials**: Anna Beispiel and Empfang (SIP). Two Quick Links.
- **NewsFeed**: «Beispiel-News» with 3 items.
- **DraftProposals**: two chat replies (Anna, Eva) and one CalendarCreate (Kick-off
  Nordlicht Phase 2, next Monday).
- Time zone `Europe/Zurich`.

### English seed (`./reseed.sh en`)

Same kinds and counts, English names:

- **Accounts**: Example Corp (Teams Org), Matrix personal, Work contacts, Personal contacts,
  Work calendar, Personal calendar, Waste collection, Office phone (SIP).
- **AddressBookSources**: «Work contacts» and «Personal contacts».
- **Persons**: Anna Example, Ben Sample, Clara Specimen, David Draft, Eva Fiction, Felix
  Placeholder and Greta Sample (`anna.example@example.com`, …); Holly Demo is the local save.
- **CalendarSources**: Work, Personal, Waste collection.
- **UnifiedEvents**: Team stand-up, Client meeting Sample Ltd, Sprint review, 1:1 with Anna,
  Dentist, Q1 planning, Choir rehearsal, Lunch with Ben, Retro, Brunch at Eva's and the
  all-day Paper collection. Retro is always today, at the next half hour, so that **Today** has a
  meeting to join.
- **Conversations**: Directs with Anna, Ben, Clara, Eva and Felix; groups «Project Northern
  Lights» and «Family»; the nameless group; meeting chat «Sprint review».
- **Channels**: General, Development, Announcements.
- **SpeedDials**: Anna Example and Reception. Quick Links: Intranet and Club website.
- **NewsFeed**: «Example News» with 3 items. The seeder also writes them to
  `profile/dav/news/rss.xml`, which `fake_dav.py` serves, so a feed refresh keeps the seed
  language.
- The same **UnifiedEvent**s lie as iCalendar files under `profile/dav/caldav/` and
  `profile/dav/ics/`. The **Hub** syncs at start and takes over what the server says, so an
  empty server would remove the seeded events.
- **DraftProposals**: replies to Anna and Eva and the CalendarCreate «Kick-off Northern Lights
  phase 2».

## Not coverable from the seed (needs a live Provider)

- **Open Chats / Groups / Channels message stream**: the store keeps only
  `ConversationSummary` and `ChannelSummary` (the latest line), not messages or images. Opening
  a conversation needs a live Teams or Matrix ChatProvider.
- **Directory hits (DirectoryPerson)** in Personen, Neuer Chat and Calls need live directory
  search.
- **Active Call cockpit and MeetingStage** need a live Call.
- **Settings → Accounts** shows Teams and Matrix as not signed in. That is real, not seeded.
- The **Personen hint** (no enabled AddressBookSource) needs both address books switched
  off. Do that in Settings, or add a seed variant. Then `./reseed.sh` restores them.

## README pictures (`scripts/dev/readme-screenshots.sh`)

The pictures in `docs/screenshots/` come only from this script. Never edit them by hand; run
the script again instead.

```bash
./scripts/dev/readme-screenshots.sh                 # from the repository root
XBABEL_APP=<path/to/xbabel-app> ./scripts/dev/readme-screenshots.sh   # skip the build
```

Dependencies: `sway` (with `swaymsg`), `grim` and `oxipng`, plus the jail's own tools
(`unshare`, `dbus-run-session`, `gnome-keyring-daemon`, `python3`) and the build
dependencies of xbabel. If one is missing, the script prints one line naming it and exits
non-zero before it builds or touches the profile. It also refuses while a jail of this
checkout runs (`./stop.sh` first), because it reseeds `profile/`.

What it does:

1. Builds `xbabel-app` with the dev fixtures (`lib/build.sh xbabel-app screenshot-fixtures`)
   into this profile's own `target/`, never the workspace `target/` or a `target-shared/`
   dir, unless `XBABEL_APP` is set (it must then be a build with that feature). Then it runs
   `./reseed.sh en` once.
2. For each picture it calls `run.sh en` with `XBABEL_LAUNCH`, optionally `XBABEL_SCREEN`, and
   `XBABEL_CAPTURE=<png>`. With `XBABEL_CAPTURE` the jail runs with `JAIL_HEADLESS=1`: no host
   Wayland socket is bound and `WAYLAND_DISPLAY` is unset. Inside the jail,
   `lib/headless-capture.sh` starts sway with the headless backend (one output `HEADLESS-1` at
   1600×1000, scale 1, no window borders, no Xwayland, no input devices), starts the **Hub**
   on it so its window fills the output, waits until two captures one second apart are equal,
   captures the output with `grim`, checks the size, compresses with `oxipng` and ends. The
   jail ends with it.
3. Nothing reaches the user's desktop: no host Wayland socket, no `wtype`, no focus change.

| Picture | `XBABEL_LAUNCH` | `XBABEL_SCREEN` |
|---------|-----------------|-----------------|
| `today.png` | `today` | |
| `calendar-week.png` | `calendar` | `calendar-week` |
| `chat-open.png` | `chats` | `chat-open` |
| `call-cockpit.png` | `today` | `call-cockpit` |
| `palette.png` | `today` | `palette` |
| `people.png` | `personen` | `personen` |
| `drafts.png` | `drafts` | `drafts-preview` |

Two runs on the same commit give pictures that differ only where the date or clock shows: the
seed is relative to today. The week picture keeps its scroll position because `calendar-week`
pins the calendar clock to noon. `scripts/dev/test-readme-screenshots.sh` tests the
missing-tool line and that the headless jail sees no Wayland socket.

Logs of the last capture: `profile/capture/{sway,app}.log`.

Earlier pictures were taken by hand on the live Hyprland desktop with `wtype` keystrokes.
That is no longer needed. If you ever type into a window with `wtype`, focus the xbabel window
by address first and confirm `hyprctl activewindow -j` shows xbabel: keystrokes once landed in
the user's editor.
