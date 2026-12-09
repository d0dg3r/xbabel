# Feature Spec: Local Call Transcript with Participant Consent

**Status:** done. Manual checks pending (user): real Teams Call (ticket 02) and a real model download (ticket 03). Decision: [ADR-0036](../../adr/0036-local-whisper-for-call-transcripts.md). Tickets: [issues/](issues/).

## Problem Statement

After a **Call**, the user has nothing but their memory. They want a written **Transcript** of what was said, so that they can look up a decision or write notes later. Cloud transcription is not an option: the audio of a work **Call** must not leave the computer.

A second problem is legal. In Switzerland (StGB Art. 179ter) and in Germany (StGB §201), recording what other people say in a private conversation needs their consent. Teams and Zoom solve this with a server banner, because their server records. xbabel transcribes on the user's own computer, so the other **Participant**s see nothing. They do not run xbabel. The **Hub** has to ask them over a path they already see or hear, count the answer of each **Participant** separately, and refuse to transcribe them until every one of them has agreed. A majority vote does not count.

## Solution

The **Hub** writes a **Transcript** of a native **Call** on this computer, with a local speech model and no cloud service.

- **Two modes.** *Own voice* transcribes only the user's microphone and needs nobody's consent. *Whole call* also transcribes the other side, and only while every remote **Participant** of the **Call** has given **TranscriptConsent**.
- **Asking for consent.** With one click in the **Call** cockpit, the user sends a fixed, bilingual request into the **Conversation** or **MeetingChat** of the **Call**: "<Account name> would like to transcribe this call locally on this computer (no cloud). Please reply «ja» / «yes» to agree, or «nein» / «no» to decline." The **Hub** reads the replies and marks each **Participant** who agrees. The user can also mark a **Participant** by hand after asking aloud, for example on a **Call** without a chat.
- **Gate.** *Whole call* capture starts only when every remote **Participant** has agreed. It pauses when someone joins without consent and stops when someone withdraws. A cockpit chip shows that capture is running, the mode, and who has agreed and who has not.
- **After the Call.** The **Hub** keeps both audio sides in memory only. After the **Call** ends it runs the speech model once over each side, merges the segments by time, and stores the **Transcript** locally with the consent record. The audio is then dropped and never touches the disk.
- **Its own Settings area.** **Settings** gains the area «Transkription». There the user turns the feature on and off, picks the model, chooses the folder the model is downloaded to (or points at a model file already on disk), and sets the compute device, language, default mode, consent request language, retention, and the per-**Account** permission. The feature is off until the user turns it on.

## User Stories

**Settings «Transkription»**

1. As a user, I want a **Settings** area «Transkription» / "Transcription", so that everything about this feature sits in one place.
2. As a user, I want transcription off until I turn it on there, so that the **Hub** never transcribes anything I have not chosen.
3. As a user, I want to turn transcription off again at any time, so that the «Transkript» control disappears from every **Call**.
4. As a user turning transcription off during a **Call**, I want capture to stop at once and the audio buffers to be dropped, so that off really means off.
5. As a user turning transcription off, I want my existing **Transcript**s and the downloaded model to stay, so that switching back on costs nothing.
6. As a user, I want to choose the model: «Schnell» (`small`) or «Genau» (`large-v3-turbo`), each with its size, so that I can trade speed against quality.
7. As a user, I want the **Hub** to suggest «Genau» when it finds a GPU and «Schnell» when it finds none, so that the default fits my computer.
8. As a user, I want to choose the folder the model is downloaded to, so that a large file lands on the disk I pick.
9. As a user, I want the user data directory of the **Hub** as the default folder, so that I can leave the choice alone.
10. As a user, I want to see the free space in the chosen folder next to the model size, so that I know whether the download fits.
11. As a user, I want a refusal before the download when the folder is not writable or too small, so that a download never fails halfway for a reason the **Hub** could see.
12. As a user, I want to start the download myself with «Herunterladen», so that nothing large is fetched without my click.
13. As a user, I want to see download progress and cancel it, so that a slow line does not lock me in.
14. As a user, I want a cancelled or broken download to leave no partial file behind, so that the folder stays clean.
15. As a user, I want the **Hub** to check the downloaded file against a fixed hash, so that a damaged or swapped file is never used.
16. As a user, I want to point the **Hub** at a model file I already have on disk, so that I do not download it twice.
17. As a user pointing at a file, I want the **Hub** to accept it only when its hash matches a known model, so that a wrong file is named as wrong.
18. As a user, I want a status per model: «nicht vorhanden», «wird geladen», «bereit», «Datei fehlt», or «Prüfsumme falsch», so that I see at once whether transcription can run.
19. As a user, I want to delete a downloaded model from **Settings**, so that I can free the disk space.
20. As a user who changes the folder, I want the **Hub** to offer to move the models it already has there, so that I do not lose a finished download.
21. As a user, I want to choose the compute device: «Automatisch», «GPU», or «CPU», so that I can keep the GPU free for other work.
22. As a user, I want **Settings** to name the GPU the **Hub** found, or say that there is none or that this build has no GPU support, so that «GPU» never fails silently.
23. As a user, I want to limit how many CPU cores the speech run may use, with «Automatisch» as the default, so that a long **Transcript** does not freeze my computer.
24. As a user, I want to choose the **Transcript** language: like the **InterfaceLanguage**, Deutsch, English, or «Automatisch erkennen», so that German **Call**s come out in German.
25. As a user, I want to choose the mode a **Call** starts with: «Aus», «Eigene Stimme», or «Ganzer Call», so that I do not have to click in every **Call**.
26. As a user with «Ganzer Call» as the start mode, I want the **Hub** to prepare the consent request but still wait for my click to send it, so that nothing is sent on my behalf.
27. As a user, I want to choose whether capture falls back to *own voice* when *whole call* is not allowed, so that my own notes keep going if I want them to.
28. As a user, I want to choose the language of the consent request: German and English, German only, or English only, so that it suits the people I call.
29. As a user, I want to see the exact request text in **Settings**, so that I know what the others will read.
30. As a user, I want to choose when the **Transcript** is written: right after the **Call** or only when I click «Jetzt schreiben», so that a busy afternoon is not slowed down.
31. As a user, I want a desktop notification when a **Transcript** is ready, which **QuietHours** silence like any other notification, so that I know when to look.
32. As a user, I want to choose how long **Transcript**s are kept: forever, 30, 90, or 365 days, so that old text deletes itself.
33. As a user, I want to see how much disk the models and the **Transcript**s use, so that I know what the feature costs.
34. As a user, I want «Alle Transkripte löschen» with a confirmation, so that I can wipe them in one step.
35. As a user, I want to allow or forbid transcription per **Account**, so that an employer **Account** whose policy forbids it never shows the control.
36. As a user, I want every one of these settings found by the **Settings** search, so that I do not have to know where they are.
37. As a user restoring a **HubBackup**, I want the transcription settings restored but no model and no **Transcript**, so that the backup stays small; a model folder that does not exist on the new computer shows «Datei fehlt».

**In the Call**

38. As a user in a native **Call**, I want a «Transkript» control in the **Call** cockpit, so that I can start it from where I already am.
39. As a user, I want the *Own voice* mode to start at once without asking anyone, so that I can keep notes of what I said without bothering the others.
40. As a user, I want the *Whole call* mode to stay off until every remote **Participant** has agreed, so that I cannot record someone by mistake.
41. As a user, I want one click to send the consent request into the **Call**'s **Conversation** or **MeetingChat**, so that I do not have to write it myself.
42. As a user, I want to see the request text before it is sent, so that nothing is sent on my behalf without me seeing it.
43. As a **Participant** without xbabel, I want the request in German and English in my normal chat, so that I understand what is asked and can answer in my own client.
44. As a user, I want a reply «ja», «yes», «ok», «okay», «einverstanden», or 👍 from a **Participant** to count as their consent, so that the others can agree in a word.
45. As a user, I want a reply «nein», «no», or 👎 to count as a refusal, so that the **Hub** never transcribes that person.
46. As a user, I want any other reply to count as no answer, so that a vague reply never turns into consent.
47. As a user, I want a 👍 reaction on the request message to count as consent where the **Provider** reports reactions, so that one tap is enough.
48. As a user, I want only replies sent after my request to count, so that an old «ok» in the **Conversation** is not taken as consent.
49. As a user, I want to mark a **Participant** as agreed by hand, with «mündlich» recorded as the way they agreed, so that a spoken «ja» counts on a **Call** without chat.
50. As a user, I want a chip per remote **Participant** in the cockpit, showing agreed, refused, or waiting, so that I see at a glance who is missing.
51. As a user, I want *Whole call* capture to start by itself the moment the last **Participant** agrees, so that I do not have to click again.
52. As a user, I want capture to pause when a **Participant** joins who has not agreed, so that the newcomer is never transcribed without consent.
53. As a user, I want a «Erneut anfragen» action after a newcomer joins, so that I can ask them with one click.
54. As a user, I want capture to stop when a **Participant** writes «stopp», «stop», «nein», or «no» after agreeing, so that consent can be withdrawn at any time.
55. As a user, I want capture to switch back to *Own voice* when *Whole call* is no longer allowed, if I choose so, so that my own notes keep going.
56. As a user, I want a clear «Transkript läuft» indicator in the cockpit while anything is captured, so that I always know when the **Hub** is listening.
57. As a user, I want to stop transcription at any time during the **Call**, so that I decide how much is captured.
58. As a user, I want the **Transcript** to be written after the **Call** ends, without slowing down the **Call** itself, so that the audio stays smooth.
59. As a user, I want to see progress while the **Transcript** is being written, so that I know it is coming.
60. As a user, I want each segment labelled «Ich» or with the remote side, so that I can tell who said what.
61. As a user in a **Call** where the **Provider** reports the dominant speaker, I want remote segments labelled with that **Participant**'s name, so that a meeting **Transcript** is readable.
62. As a user, I want each segment to show its time from the start of the **Call**, so that I can find a passage.
63. As a user, I want to find the **Transcript** from the **Conversation** or **MeetingChat** of the **Call**, so that it sits next to the chat of that meeting.
64. As a user, I want to copy a **Transcript** as plain text, so that I can paste it into my notes.
65. As a user, I want to delete a **Transcript**, so that I can remove it when it is no longer needed.
66. As a user, I want the consent record stored with the **Transcript**, saying who agreed, when, and how, so that I can show it if asked.
67. As a user, I want the audio never written to disk, so that only text remains of the **Call**.
68. As a user in a **MeetingStage**, I want the «Transkript» control to be absent, so that I am not promised something the **Hub** cannot hear.
69. As a user in a **Call** whose **Provider** cannot list the **Participant**s, I want only *Own voice* to be offered, so that consent cannot be skipped by accident.
70. As a user, I want no **Transcript** and no audio to leave the computer, so that the promise in the request is true.

## Implementation Decisions

- **New vocabulary.** **Transcript** and **TranscriptConsent** join `GLOSSARY.md`. A **Transcript** belongs to one **Call** and one **Account**.
- **Native Calls only.** Transcription covers the **Call**s whose audio runs through the in-tree `calling` engine: Teams Org, Teams Personal 1:1, and Jitsi joined natively. A **MeetingStage** is out of reach (its audio plays in Chromium), and the SIP **Provider** is still the stand-in without audio.
- **Where the audio comes from.** The `calling` engine already holds both sides as PCM: the microphone after the mic chain (DeepFilterNet3 or WebRTC NS), which is what the others hear, and the remote audio stream it plays out. A capture tap on each side copies frames, resampled to 16 kHz mono i16, into two in-memory buffers that share one clock from the start of capture. The tap is off unless the **Hub** turns it on, and a paused tap drops frames but keeps the clock running. Buffers are capped at four hours per side (about 460 MB for both). Capture stops at the cap.
- **One deep module decides what may be captured.** A **Hub**-side consent model takes the **Call**'s **Participant**s (from the **Call** tiles), the chosen mode, the time the request was sent, the replies and reactions in the **Call**'s **Conversation** or **MeetingChat**, and manual marks. It answers with one capture state: off, *own voice*, *whole call*, or paused, plus the **TranscriptConsent** of each remote **Participant** (agreed, refused, waiting, and the way: reply, reaction, or «mündlich»). The rules:

  | Situation | Capture |
  |---|---|
  | Mode *own voice* | microphone only |
  | Mode *whole call*, every remote **Participant** agreed | both sides |
  | *Whole call*, one or more waiting | microphone only if the user chose the fallback, else off |
  | *Whole call*, someone refused or withdrew | stop the remote side; same fallback rule |
  | A **Participant** joins without consent | pause the remote side until they agree |
  | **Provider** reports no **Participant**s | *whole call* not offered |

- **Reading answers.** Only messages and reactions after the request count. A reply's words are matched whole and case-insensitive against two fixed lists. Yes: «ja», «yes», «ok», «okay», «einverstanden», 👍. No: «nein», «no», «stopp», «stop», 👎. Anything else is no answer. A no after a yes withdraws consent.
- **Sending the request is a user action.** The user sees the request text and sends it with one click. The **Hub** never sends it by itself, also not to a newcomer. This keeps ADR-0013 intact: nothing is sent without a human.
- **Local speech engine.** whisper.cpp through the `whisper-rs` crate, in a new workspace crate behind a small transcriber trait (PCM and language in, timed segments out), so that **Hub** tests use a stand-in. Models are ggml files downloaded on demand into the model folder from **Settings** and checked against a fixed hash: `small` (q5_1, about 190 MB) as *fast* and `large-v3-turbo` (q5_0, about 550 MB) as *accurate*. CUDA is a cargo feature. The build without it runs on the CPU. ADR-0036 records the choice and the test behind it.
- **Batch after the Call, not live.** When the **Call** ends or the user stops, the **Hub** hands both buffers to a background job off the **Hub** tick (the same rule as the network-off-the-hub-tick spec). The job transcribes each side on its own, merges the segments by start time, labels them, stores the **Transcript**, and drops the buffers. The **Hub** shows progress and the finished **Transcript**.
- **Labels.** Microphone segments are «Ich». Remote segments carry the dominant speaker at the segment's start when the **Provider** reports one, otherwise «Gegenseite».
- **Storage.** **Transcript**s and their consent record live in the local store, next to the **Call**'s **Conversation**. They are not in a **HubBackup**, like chat history.
- **Settings area «Transkription».** A new `SettingsArea` next to **Babelfish**, with these fields. Each field is a `SettingsField` that the **Settings** search finds, and its copy comes from the **Hub** catalog in both **InterfaceLanguage**s:

  | Field | Values | Default |
  |---|---|---|
  | Transkription | on / off | off |
  | Modell | «Schnell» (`small` q5_1, ~190 MB) / «Genau» (`large-v3-turbo` q5_0, ~574 MB) | «Genau» with a GPU, «Schnell» without |
  | Modellordner | a folder chosen through the XDG file chooser portal | the **Hub**'s user data directory, subfolder `models` |
  | Modelldatei | per model: «Herunterladen» / «Abbrechen» / «Löschen» / «Vorhandene Datei wählen…», plus status | — |
  | Rechenwerk | «Automatisch» / «GPU» / «CPU» | «Automatisch» |
  | CPU-Kerne | «Automatisch» (half the cores) / 1 … all cores | «Automatisch» |
  | Sprache | like **InterfaceLanguage** / Deutsch / English / «Automatisch erkennen» | like **InterfaceLanguage** |
  | Startmodus | «Aus» / «Eigene Stimme» / «Ganzer Call» | «Aus» |
  | Rückfall auf eigene Stimme | on / off | on |
  | Sprache der Anfrage | Deutsch + English / Deutsch / English | Deutsch + English |
  | Transkript schreiben | «Gleich nach dem Call» / «Nur auf Klick» | «Gleich nach dem Call» |
  | Aufbewahren | «Immer» / 30 / 90 / 365 Tage | «Immer» |
  | Pro **Account** | allowed / forbidden, one row per **Account** | allowed |
  | Speicher | models and **Transcript**s in MB, «Alle Transkripte löschen» | — |

- **Model status is one state per model**: missing, downloading (with progress), ready, file missing, or wrong hash. The **Hub** derives it from the folder and the fixed hash list, never from a stored flag, so a moved or deleted file shows up as it is.
- **Download.** The **Hub** checks the folder is writable and has room for the file before it starts. It downloads over HTTPS from the Hugging Face repository of whisper.cpp into a `.part` file off the **Hub** tick, checks the hash, and renames it only then. Cancel or failure deletes the `.part` file. «Vorhandene Datei wählen…» hashes the chosen file and accepts it only when it matches a known model. The **Hub** then remembers that path for that model, so the file is not copied.
- **Changing the folder** offers to move the models already there. A model the user picked from elsewhere stays where it is.
- **Compute device.** «GPU» is offered only when the build has the CUDA feature and the computer reports an NVIDIA GPU. **Settings** names the GPU it found. Otherwise **Settings** says why the option is missing. «Automatisch» uses the GPU when it is offered, else the CPU.
- **Off really means off.** Turning the feature off stops any capture, drops the buffers, and hides the cockpit control. It keeps models and **Transcript**s. A forbidden **Account** behaves as off for its **Call**s.
- **Retention** runs at **Hub** start and once a day, and deletes **Transcript**s older than the chosen age together with their consent records.
- **Notification.** «Transkript bereit» is a desktop notification and follows the **Hub** notification switch and **QuietHours**.
- **HubBackup.** The settings travel in the **Hub** configuration and so in a **HubBackup**. Models and **Transcript**s do not.

## Testing Decisions

- **One Hub seam for consent.** Tests drive `HubController` with a **Provider** fixture that reports **Call** tiles, messages and reactions in the **Call**'s **Conversation**, and joins and leaves. They check only the capture state and each **Participant**'s **TranscriptConsent**. Each row of the table above has a test, as do the reply word lists, a reply sent before the request, a withdrawal, a newcomer, and a **Provider** without **Participant**s.
- **The request is not auto-sent.** A test shows that a newcomer gets no message until the user sends «Erneut anfragen».
- **Transcriber stand-in.** **Hub** tests use a stand-in transcriber that returns fixed segments. They check merge order, labels, the stored consent record, and that the buffers are gone after the job. They never load a model.
- **Capture tap in the `calling` engine.** An engine test feeds known frames through the mic chain and a remote stream and checks that the tap gets 16 kHz frames on one clock, nothing while off, and a kept clock while paused. No sound card is needed, as in the SIP loopback test of telephony-live ticket 04.
- **Real model, manual check.** A checkbox that says a **Transcript** is readable German is ticked only after a person read the **Transcript** of a real **Call** on this computer. A green headless test alone leaves it open.
- **Settings at the Hub seam.** Tests drive the **Settings** read model on `HubController` with a stand-in computer (GPU or none, free space, a writable or locked folder) and a stand-in downloader and hasher. They cover off by default, off during a **Call** dropping the buffers, the model default with and without a GPU, each model status, the refusal before a download, cancel leaving no `.part` file, a wrong hash, picking an existing file, moving models on a folder change, a forbidden **Account** hiding the control, the start mode with the request prepared but unsent, retention by age, and **Settings** search hits for every field.
- **Visible controls.** The cockpit chip, the «Transkript» control, and the **Settings** rows name their `ui_*.rs` files and `main.rs`, as the issue tracker requires.
- Prior art: the **Call** tile and dominant speaker tests in the **Hub** call tests, the stand-in computer of the **DeviceCheck** tests, and the background jobs of the network-off-the-hub-tick spec.

## Out of Scope

- Live captions during the **Call**.
- Transcription in a **MeetingStage** (Google Meet, Zoom, Jitsi in the browser) and on SIP until rvoip carries audio.
- Telling the voices on the remote side apart beyond the **Provider**'s dominant speaker (no diarisation model).
- A summary or action items from a **Transcript** through **Babelfish**; a follow-up spec can add it as a **DraftProposal**.
- Asking for consent by an announcement or DTMF on SIP.
- Editing the consent request text or the reply word lists in **Settings**.
- More models than *fast* and *accurate*, or models from a URL the user types.
- GPU support other than CUDA (Vulkan, ROCm, Metal).
- Recording audio files.
- macOS and Windows specifics beyond what `whisper-rs` builds by itself.

## Further Notes

- This is not legal advice. The design follows the rule that every **Participant** consents for themselves and that consent can be withdrawn. Organisations may need their own policy on top.
- The numbers of the Whisper test live in ADR-0036. Before *fast* (`small`) becomes the default without a GPU, a longer recording should be run on both paths; the CPU run of the test lost punctuation and capitals.
- Teams Org may also offer its own cloud transcription. The **Hub** neither uses nor replaces it.
