# xbabel

xbabel is a focused desktop communication and calendar hub that unites work and personal accounts for chat, telephony, video meetings, and scheduling. It takes the useful daily slice of each original client and does not clone that client.

## Language

### Core Identity & Multi-Account Model

**Hub**:
The unified desktop application surface combining **CalendarSource** schedules, **Conversation**s, native **Call** sessions, **MeetingStage** rooms, and **Person**-linked **MailMessage** history. A rudimentary mail list of **MailMessage**s is planned.
_Avoid_: Super-app, universal messenger, workspace

**Command Palette**:
The **Hub**'s one keyboard surface, opened with Ctrl+K from any section, for quick commands and for cached **UnifiedEvent**, **Conversation**, **Channel**, and **Person** hits under the active **Context**.
_Avoid_: globale Suche, omnibox, spotlight

**MessageReminder**:
The user's wish to see one message again at a chosen time. The **Provider** keeps it in the **Account**, so it is the same on every device; once due, it stands above the reply list of **Today** until the user says it is done. Distinct from the notice before a **UnifiedEvent** and from a **MeetingTimer**.
_Avoid_: Todo, follow-up, saved message

**Today**:
The **Hub**'s landing section, opened on a fresh start, for the current local day: that day's **UnifiedEvent**s, the next joinable **UnifiedEvent** or the live **Call** / **MeetingStage**, unread Direct **Conversation**s, and a Group, **MeetingChat**, or **Channel** only when its **Provider** reports a mention or a reply to the user. Due **MessageReminder**s stand above that list. **NewsItem**s from subscribed **NewsFeed**s stay on **Today**; a short unread-mail line is planned.
_Avoid_: Alltag, dashboard, home, overview

**Provider**:
A communication or calendar integration implementing xbabel's capability contracts, either compiled natively in Rust or connected as an out-of-process IPC plugin.
_Avoid_: Adapter, connector, driver, integration

**Account**:
A single configured user identity on a **Provider** (such as a Microsoft Teams org tenant, a personal Microsoft account, a Google account, or a SIP extension) running concurrently in isolation. The name the **Hub** shows is the user's label for that **Account** and is separate from the **Provider** identity (email, handle, host, or extension).
_Avoid_: Profile, tenant, login, credential

**Context**:
A user-facing grouping and filter mode (**Work**, **Personal**, or **All**) assigned to each **Account**, **CalendarSource**, **AddressBookSource**, and **MailSource**, governing notification quiet hours and visual badges.
_Avoid_: Workspace, mode, profile

**Session**:
The live runtime authentication state for an **Account**—either a Teams browser profile that stays signed in without a window, or an OS-keyring credential handle (Google, CalDAV, SIP, Slack, Matrix).
_Avoid_: Token, cookie jar, login state, browser window

### Chat, Calls & Meetings

**Conversation**:
A Direct, a Group, a bot thread, or a **MeetingChat** on one **Account**, shown with that **Account**'s badge and, for a Direct, the other **Participant**'s email when known. Direct and bot share one list; Group and **MeetingChat** share another.
_Avoid_: Room, DM, channel, thread (when referring to the top-level entity); peer account (the other party is a **Participant**, not an **Account**)

**MeetingChat**:
A **Conversation** that belongs to a meeting, distinct from the **Call** or **MeetingStage** in that meeting.
_Avoid_: Call, MeetingStage, Channel

**Channel**:
A posts-and-replies space inside a team on a Teams Org **Account**. It has its own list, apart from **Conversation**s. A file, an adaptive card, a reaction, a GIF, or a **CodeBlock** belongs to a message in a **Channel** or a **Conversation**.
_Avoid_: Conversation, room, thread (when meaning the channel itself)

**CodeBlock**:
A fenced or preformatted source fragment on a message in a **Channel** or a **Conversation**, with its source text and a language name when one is known.
_Avoid_: Attachment, file, snippet widget

**PendingMessage**:
A message the user sent from the **Hub** in a **Conversation** or a **Channel** that its **Provider** has not yet confirmed. It shows as sending, or as not sent once the **Provider** refused it; the user may retry or discard it.
_Avoid_: Outbox, optimistic line, local line, draft

**ScheduledMessage**:
A message the user wrote and timed to send later, belonging to a **Conversation** or a **Channel**. Teams holds it and sends it at that time.
_Avoid_: DraftProposal, draft, outbox

**Call**:
A **Hub**-owned real-time audio, video, and screen-share session: a 1:1, a call started from a group **Conversation**, a scheduled Teams meeting, or a telephony session (SIP/VoIP). A Teams Org meeting is a **Call**. A Teams Personal 1:1 is a **Call** once that **Account**'s engine runs, or its page can place one; a Personal group **Call** and a Personal scheduled meeting are not. A Jitsi meeting is a **Call** when the **Hub** joins it natively.
_Avoid_: Web meeting, conference tab, MeetingStage

**Hold**:
A pause of a connected Teams Org 1:1 **Call**, placed by this **Account** or by the other side. While this **Account** has a second **Call**, the one on **Hold** waits beside it; the two can become one group **Call**. A meeting is not on **Hold**, and SIP hold is a separate later telephony feature.
_Avoid_: Park, Halten (as a SIP name), mute

**MeetingTimer**:
The countdown everybody in a Teams meeting sees. An organizer or presenter starts and cancels it. It is not a reminder, and the **Hub** does not keep it after the **Call**.
_Avoid_: Countdown (as a code name), alarm, reminder, Stoppuhr

**Lobby**:
The waiting room of a meeting, before a moderator admits a **Participant**. It covers people waiting to enter and this **Account** waiting to enter.
_Avoid_: Waiting room (as a code name), MeetingStage lobby fallback

**RecordingConsent**:
A **Participant**'s agreement to a Teams cloud recording of a **Call**. It is distinct from **TranscriptConsent**.
_Avoid_: TranscriptConsent, opt-in, recording permission (as a code name)

**CallReport**:
The audio summary of one **Call** after it ends: codec, bitrate, loss, and dropouts. It lives only in the current **Hub** session.
_Avoid_: CallHealth, diagnostics dump, call history

**Ringtone**:
The one sound the **Hub** plays on the saved speaker, or on the system default when none is saved, while an incoming **Call** rings. It stays silent when the **Hub** notification sound is off or **QuietHours** apply.
_Avoid_: Klingelton picker, ring sound theme, CallTone

**CallTone**:
A sound the **Hub** plays so that the user hears what happens in a **Call** they placed or held: the ringback while the other side rings, the busy tone when it declines or is busy, and the end tone when a connected **Call** ends. A tone from the network takes its place. A **CallTone** is not a notification, and **QuietHours** do not silence it.
_Avoid_: Ringtone, Klingelton, notification sound, Freizeichen (as a code name)

**Transcript**:
The text of one native **Call**, written on this computer by a local speech model after the **Call** ends. Its segments carry a time and a side («Ich» or the remote side). The audio is never stored.
_Avoid_: Recording, Aufnahme, Mitschnitt, minutes, captions

**TranscriptConsent**:
One remote **Participant**'s answer to the request to transcribe a **Call**: agreed, refused, or waiting, and how it was given (reply, reaction, or spoken). Every remote **Participant** must have agreed before the remote side of a **Call** enters a **Transcript**.
_Avoid_: Vote, Abstimmung, opt-in (as a group decision)

**SpeedDial**:
A saved target on the idle **Calls** surface that places a **Call** through one **Account**.
_Avoid_: Favorite, contact shortcut, buddy, quick dial

**MeetingStage**:
An isolated, embedded web-based meeting surface hosted inside the **Hub** for browser-native video platforms (Google Meet, Zoom, Jitsi, Nextcloud Talk, BigBlueButton). A scheduled Teams Personal meeting stays a **MeetingStage** until Personal meeting-as-**Call** is captured, even after Personal 1:1 **Call**s work. A Jitsi meeting becomes a **MeetingStage** when the **Hub** cannot join it natively (lobby, E2EE, sign-in, or a server that refuses the client).
_Avoid_: Browser tab, popup, iframe, external browser

**Participant**:
A person appearing in a **Conversation**, **Channel**, **Call**, or **MeetingStage**, which the **Hub** may resolve to a **Person** when identity is known.
_Avoid_: Attendee, peer, member (when meaning the resolvable identity hook)

**Avatar**:
The photo of a **Participant** or **Person** shown in the **Hub**, the same in every **Account** where that identity appears. Without a real photo the **Hub** shows its own monogram; a placeholder silhouette or initials image from a **Provider** is not an **Avatar**.
_Avoid_: Profile picture, photo, picture, user tile

**Logo**:
The image of a team, shown on each of its **Channel**s. A **Provider**'s initials image is not a **Logo**.
_Avoid_: Team avatar, team icon, channel picture

**Presence**:
The availability of an **Account** or a **Participant**, as shown in the **Hub**. A person chooses Available, Busy, Away, or Offline. In a **Call**, that **Account** shows InCall.
_Avoid_: Status, online light, activity indicator, Do not disturb, Be right back

**QuietHours**:
A **Context**'s daily window during which the **Hub** keeps notification sound and desktop notifications off. It is not **Presence**.
_Avoid_: Do not disturb, status, presence

### People, Address Books & Mail

**Person**:
A merged real-world identity assembled from **AddressBookSource** entries, known email addresses, or an explicit local save of a **DirectoryPerson**'s name and email. It anchors that individual's linked **MailMessage** history and belongs to each **Context** of those entries and of its kept **Account**s. An **Account** is kept when a **DirectoryPerson** is saved onto it, or when Chat or **Call** uses that **Account** for a **Person** who already exists. The save does not create an **AddressBookSource** entry. An explicit write onto a chosen **AddressBookSource** does.
_Avoid_: Contact, correspondent, buddy, address-book entry (when meaning the merged identity)

**DirectoryPerson**:
A live directory hit belonging to one **Account**, from that **Account**'s people search. It stays a **DirectoryPerson** when its email matches a **Person**, including after an explicit local save of its name and email onto a **Person**. Opening one starts a **Conversation** with a **Participant** and, on call-capable **Account**s, can place a 1:1 **Call** against that **Conversation**.
_Avoid_: Person, contact, search result (when meaning the merged identity)

**AddressBookSource**:
A toggleable external contacts directory exposed by an **Account** (Microsoft Graph contacts, Google People, or CardDAV), synced into the **Hub** and contributing to **Person** merge. An explicit write changes one entry on that source, or copies a **Person** onto sources the user selected.
_Avoid_: Contact provider, directory feed, Rolodex

**MailSource**:
A mailbox exposed by an **Account** (Microsoft Graph mail, Gmail, or IMAP) from which the **Hub** syncs **MailMessage**s for **Person**-linked history. A rudimentary mail list and search are planned. Folders, labels, rules, and signatures stay on the original mail client.
_Avoid_: Inbox, email account, mail provider (when meaning the syncable mailbox handle)

**MailMessage**:
A single email synced from a **MailSource**, linked to the **Person**(s) addressed on it, and shown on that **Person**'s sheet. The **Hub** has no folder tree for these messages. A rudimentary mail list is planned.
_Avoid_: Email, mail item, thread (when meaning one message)

### Calendar & Scheduling

**CalendarSource**:
A toggleable, color-coded external schedule exposed by an **Account** (Outlook/Teams, Google Calendar, CalDAV/iCloud, or read-only ICS), carrying its own read/write capability. At most one enabled, writable **CalendarSource** is the default for its **Context**. Listed with **CalendarSource**s of other **Account**s, it is identified by its **Account**'s Hub label.
_Avoid_: Calendar provider, feed

**UnifiedEvent**:
A deduplicated calendar entry produced by merging matching records across one or more **CalendarSource**s (via iCal UID or join URL), enriched with Smart-Join **MeetingPlatform** detection.
_Avoid_: Appointment, meeting item, merged invite

**Invitation**:
A **MailMessage** in an IMAP **MailSource** whose iCalendar part (inline `text/calendar` or an `.ics` attachment) carries `METHOD:REQUEST` or `METHOD:CANCEL`. The **Hub** turns it into a **UnifiedEvent** in that **MailSource**'s **InvitationCalendar**, updates it, or removes it.
_Avoid_: Invite mail, meeting request (when meaning the mail), iMIP message

**InvitationCalendar**:
The writable CalDAV or Google **CalendarSource** the user assigned to an IMAP **MailSource** for its **Invitation**s. Without one, the **Hub** ignores that mailbox's **Invitation**s.
_Avoid_: Default calendar (that is per **Context**), inbox calendar

### Today Briefing & News

**NewsFeed**:
A user-subscribed RSS or Atom source belonging to a **Context** and an optional category, periodically fetched into **Today** and stored in the **Hub** configuration (and included in a **HubBackup**). Distinct from a **CalendarSource**.
_Avoid_: Calendar feed, RSS channel, subscription source

**NewsItem**:
A single article entry fetched from a **NewsFeed**, carrying title, link, optional plain-text excerpt, publication timestamp, and local read state persisted in SQLite (outside **HubBackup**).
_Avoid_: Post, message, story, article card

### Agent & Intelligence

**Babelfish**:
The draft-only local MCP server and opt-in Hub UI (translate / summarise) that may only create **DraftProposal**s for human Accept — never auto-send or place calls (ADR-0013).
_Avoid_: Copilot, autopilot agent, autonomous assistant

**DraftProposal**:
A read-derived reply or scheduling suggestion (`ChatReply` / `CalendarCreate` / `CalendarUpdate`) produced by Babelfish (MCP or Hub UI) that always requires explicit human confirmation before send/save. Bound to a **Context**; stored until Accept (Composer / Event-Editor prefill) or discard.
_Avoid_: Auto-reply, bot message, autonomous action

### Hub configuration

**Settings**:
The **Hub** section for **Account**s, Hub-wide preferences, **Babelfish**, and **HubBackup**s.
_Avoid_: Options, preferences dialog, profile

**InterfaceLanguage**:
The single active language of the **Hub**, either German in Swiss spelling or English.
_Avoid_: Locale, bilingual labels

**HubTextSize**:
The single text size of the **Hub**, either the standard size or one step larger. Title, body, and meta share that step. It is not the **InterfaceLanguage**, and it does not size a **MeetingStage**.
_Avoid_: Theme, zoom, density, font, display scaling

**HubCallDevices**:
The **Hub**'s saved microphone, speaker, and camera, each the system default or one device the computer offers, listed without an **Account**. A **Call** starts from them; a choice during the **Call** does not replace them, and they do not apply to a **MeetingStage**.
_Avoid_: Audio settings, sound devices, input device

**DeviceCheck**:
A check of the saved **HubCallDevices** in **Settings**. It plays and shows those devices on this computer and is not a **Call**.
_Avoid_: Test call, Testanruf, sound test

**HubBackup**:
A named, passphrase-sealed copy of the **Hub** configuration, its secrets, and each Teams **Account**'s **Session** profile. Calendar, mail, chat, and **DraftProposal** history sit outside it. The live **Session** still keeps secrets in the OS keyring.
_Avoid_: Settings export, plain config file, token dump, full data dump

**StartNotice**:
A notice the **Hub** shows once after start when it could not use its saved configuration or its cache as they were: it names what the **Hub** did instead and where the untouched file lies.
_Avoid_: Error dialog, crash screen, recovery mode

### Diagnosis

**DiagnosticEvent**:
A structured, secret-free developer record from the **Hub** process, distinct from a **HubBackup** and from a **Session**.
_Avoid_: Log line, debug dump, telemetry, HubBackup
