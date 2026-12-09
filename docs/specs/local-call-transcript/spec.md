# Feature Spec: Local Call Transcript with Participant Consent

**Status:** ready-for-agent. Decision: [ADR-0036](../../adr/0036-local-whisper-for-call-transcripts.md). Tickets are not cut yet.

## Problem Statement

After a **Call**, the user has nothing but their memory. They want a written **Transcript** of what was said, so that they can look up a decision or write notes later. Cloud transcription is not an option: the audio of a work **Call** must not leave the computer.

A second problem is legal. In Switzerland (StGB Art. 179ter) and in Germany (StGB §201), recording what other people say in a private conversation needs their consent. Teams and Zoom solve this with a server banner, because their server records. xbabel transcribes on the user's own computer, so the other **Participant**s see nothing. They do not run xbabel. The **Hub** has to ask them over a path they already see or hear, count the answer of each **Participant** separately, and refuse to transcribe them until every one of them has agreed. A majority vote does not count.

## Solution

The **Hub** writes a **Transcript** of a native **Call** on this computer, with a local speech model and no cloud service.

- **Two modes.** *Own voice* transcribes only the user's microphone and needs nobody's consent. *Whole call* also transcribes the other side, and only while every remote **Participant** of the **Call** has given **TranscriptConsent**.
- **Asking for consent.** With one click in the **Call** cockpit, the user sends a fixed, bilingual request into the **Conversation** or **MeetingChat** of the **Call**: "<Account name> would like to transcribe this call locally on this computer (no cloud). Please reply «ja» / «yes» to agree, or «nein» / «no» to decline." The **Hub** reads the replies and marks each **Participant** who agrees. The user can also mark a **Participant** by hand after asking aloud, for example on a **Call** without a chat.
- **Gate.** *Whole call* capture starts only when every remote **Participant** has agreed. It pauses when someone joins without consent and stops when someone withdraws. A cockpit chip shows that capture is running, the mode, and who has agreed and who has not.
- **After the Call.** The **Hub** keeps both audio sides in memory only. After the **Call** ends it runs the speech model once over each side, merges the segments by time, and stores the **Transcript** locally with the consent record. The audio is then dropped and never touches the disk.

## User Stories

1. As a user, I want to turn transcription on in **Settings**, so that the **Hub** never transcribes anything until I have chosen to.
2. As a user turning transcription on, I want the **Hub** to download the speech model once, with its size shown first, so that I know what lands on my disk.
3. As a user, I want to choose between a fast model and an accurate one in **Settings**, so that a computer without a strong GPU still works.
4. As a user, I want transcription to use the GPU when one is there and the CPU otherwise, so that I do not have to configure anything.
5. As a user in a native **Call**, I want a «Transkript» control in the **Call** cockpit, so that I can start it from where I already am.
6. As a user, I want the *Own voice* mode to start at once without asking anyone, so that I can keep notes of what I said without bothering the others.
7. As a user, I want the *Whole call* mode to stay off until every remote **Participant** has agreed, so that I cannot record someone by mistake.
8. As a user, I want one click to send the consent request into the **Call**'s **Conversation** or **MeetingChat**, so that I do not have to write it myself.
9. As a user, I want to see the request text before it is sent, so that nothing is sent on my behalf without me seeing it.
10. As a **Participant** without xbabel, I want the request in German and English in my normal chat, so that I understand what is asked and can answer in my own client.
11. As a user, I want a reply «ja», «yes», «ok», «okay», «einverstanden», or 👍 from a **Participant** to count as their consent, so that the others can agree in a word.
12. As a user, I want a reply «nein», «no», or 👎 to count as a refusal, so that the **Hub** never transcribes that person.
13. As a user, I want any other reply to count as no answer, so that a vague reply never turns into consent.
14. As a user, I want a 👍 reaction on the request message to count as consent where the **Provider** reports reactions, so that one tap is enough.
15. As a user, I want only replies sent after my request to count, so that an old «ok» in the **Conversation** is not taken as consent.
16. As a user, I want to mark a **Participant** as agreed by hand, with «mündlich» recorded as the way they agreed, so that a spoken «ja» counts on a **Call** without chat.
17. As a user, I want a chip per remote **Participant** in the cockpit, showing agreed, refused, or waiting, so that I see at a glance who is missing.
18. As a user, I want *Whole call* capture to start by itself the moment the last **Participant** agrees, so that I do not have to click again.
19. As a user, I want capture to pause when a **Participant** joins who has not agreed, so that the newcomer is never transcribed without consent.
20. As a user, I want a «Erneut anfragen» action after a newcomer joins, so that I can ask them with one click.
21. As a user, I want capture to stop when a **Participant** writes «stopp», «stop», «nein», or «no» after agreeing, so that consent can be withdrawn at any time.
22. As a user, I want capture to switch back to *Own voice* when *Whole call* is no longer allowed, if I choose so, so that my own notes keep going.
23. As a user, I want a clear «Transkript läuft» indicator in the cockpit while anything is captured, so that I always know when the **Hub** is listening.
24. As a user, I want to stop transcription at any time during the **Call**, so that I decide how much is captured.
25. As a user, I want the **Transcript** to be written after the **Call** ends, without slowing down the **Call** itself, so that the audio stays smooth.
26. As a user, I want to see progress while the **Transcript** is being written, so that I know it is coming.
27. As a user, I want each segment labelled «Ich» or with the remote side, so that I can tell who said what.
28. As a user in a **Call** where the **Provider** reports the dominant speaker, I want remote segments labelled with that **Participant**'s name, so that a meeting **Transcript** is readable.
29. As a user, I want each segment to show its time from the start of the **Call**, so that I can find a passage.
30. As a user, I want to find the **Transcript** from the **Conversation** or **MeetingChat** of the **Call**, so that it sits next to the chat of that meeting.
31. As a user, I want to copy a **Transcript** as plain text, so that I can paste it into my notes.
32. As a user, I want to delete a **Transcript**, so that I can remove it when it is no longer needed.
33. As a user, I want the consent record stored with the **Transcript**, saying who agreed, when, and how, so that I can show it if asked.
34. As a user, I want the audio never written to disk, so that only text remains of the **Call**.
35. As a user, I want the language of the **Transcript** to default to my **InterfaceLanguage**, with «automatisch» as an option, so that German **Call**s come out in German.
36. As a user in a **MeetingStage**, I want the «Transkript» control to be absent, so that I am not promised something the **Hub** cannot hear.
37. As a user in a **Call** whose **Provider** cannot list the **Participant**s, I want only *Own voice* to be offered, so that consent cannot be skipped by accident.
38. As a user, I want no **Transcript** and no audio to leave the computer, so that the promise in the request is true.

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
- **Local speech engine.** whisper.cpp through the `whisper-rs` crate, in a new workspace crate behind a small transcriber trait (PCM and language in, timed segments out), so that **Hub** tests use a stand-in. Models are ggml files downloaded on demand into the user data directory and checked against a fixed hash: `small` (q5_1, about 190 MB) as *fast* and `large-v3-turbo` (q5_0, about 550 MB) as *accurate*. CUDA is a cargo feature. The build without it runs on the CPU. ADR-0036 records the choice and the test behind it.
- **Batch after the Call, not live.** When the **Call** ends or the user stops, the **Hub** hands both buffers to a background job off the **Hub** tick (the same rule as the network-off-the-hub-tick spec). The job transcribes each side on its own, merges the segments by start time, labels them, stores the **Transcript**, and drops the buffers. The **Hub** shows progress and the finished **Transcript**.
- **Labels.** Microphone segments are «Ich». Remote segments carry the dominant speaker at the segment's start when the **Provider** reports one, otherwise «Gegenseite».
- **Storage.** **Transcript**s and their consent record live in the local store, next to the **Call**'s **Conversation**. They are not in a **HubBackup**, like chat history.
- **Settings.** One switch for transcription (off by default), the model choice with download and size, the language (**InterfaceLanguage** or automatic), and the fallback to *own voice*.

## Testing Decisions

- **One Hub seam for consent.** Tests drive `HubController` with a **Provider** fixture that reports **Call** tiles, messages and reactions in the **Call**'s **Conversation**, and joins and leaves. They check only the capture state and each **Participant**'s **TranscriptConsent**. Each row of the table above has a test, as do the reply word lists, a reply sent before the request, a withdrawal, a newcomer, and a **Provider** without **Participant**s.
- **The request is not auto-sent.** A test shows that a newcomer gets no message until the user sends «Erneut anfragen».
- **Transcriber stand-in.** **Hub** tests use a stand-in transcriber that returns fixed segments. They check merge order, labels, the stored consent record, and that the buffers are gone after the job. They never load a model.
- **Capture tap in the `calling` engine.** An engine test feeds known frames through the mic chain and a remote stream and checks that the tap gets 16 kHz frames on one clock, nothing while off, and a kept clock while paused. No sound card is needed, as in the SIP loopback test of telephony-live ticket 04.
- **Real model, manual check.** A checkbox that says a **Transcript** is readable German is ticked only after a person read the **Transcript** of a real **Call** on this computer. A green headless test alone leaves it open.
- **Visible controls.** The cockpit chip, the «Transkript» control, and the **Settings** rows name their `ui_*.rs` files and `main.rs`, as the issue tracker requires.
- Prior art: the **Call** tile and dominant speaker tests in the **Hub** call tests, the stand-in computer of the **DeviceCheck** tests, and the background jobs of the network-off-the-hub-tick spec.

## Out of Scope

- Live captions during the **Call**.
- Transcription in a **MeetingStage** (Google Meet, Zoom, Jitsi in the browser) and on SIP until rvoip carries audio.
- Telling the voices on the remote side apart beyond the **Provider**'s dominant speaker (no diarisation model).
- A summary or action items from a **Transcript** through **Babelfish**; a follow-up spec can add it as a **DraftProposal**.
- Asking for consent by an announcement or DTMF on SIP.
- Recording audio files.
- macOS and Windows specifics beyond what `whisper-rs` builds by itself.

## Further Notes

- This is not legal advice. The design follows the rule that every **Participant** consents for themselves and that consent can be withdrawn. Organisations may need their own policy on top.
- The numbers of the Whisper test live in ADR-0036. Before *fast* (`small`) becomes the default without a GPU, a longer recording should be run on both paths; the CPU run of the test lost punctuation and capitals.
- Teams Org may also offer its own cloud transcription. The **Hub** neither uses nor replaces it.
