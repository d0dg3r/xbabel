# Local Whisper for Call Transcripts

The **Hub** writes a **Transcript** of a native **Call** with whisper.cpp on this computer, after the **Call** ends. The audio never leaves the computer and is never written to disk. The engine sits behind a small transcriber trait in its own workspace crate and uses the `whisper-rs` bindings. Models are ggml files that the **Hub** downloads when the user turns transcription on: `large-v3-turbo` (q5_0, 574 MB) as *accurate* and `small` (q5_1, about 190 MB) as *fast*. The GPU is used when there is one. Otherwise the CPU does the work. The remote side enters a **Transcript** only with the **TranscriptConsent** of every remote **Participant**, as the [`local-call-transcript`](../specs/local-call-transcript/spec.md) spec describes.

## Considered Options

- **A cloud speech service (Azure, Google, OpenAI, Teams' own transcription):** rejected. The audio of a work **Call** would leave the computer, and the consent request promises that it does not.
- **Live transcription with a voice-activity detector cutting the stream into chunks:** rejected for the first version. It needs streaming, a latency budget, and steady GPU or CPU load during the **Call**, next to DeepFilterNet3 and video. A run after the **Call** has no time pressure, so it can use the better model and costs nothing while the **Call** runs. Live captions can come later on the same engine.
- **sherpa-onnx with Whisper or Parakeet models:** not chosen. It would reuse the ONNX runtime that DeepFilterNet3 brings, and it streams natively. But whisper.cpp is the plainer path for batch use, with one model file and German results checked on this computer. If live captions come, sherpa-onnx gets a second look.
- **Vosk / Kaldi:** rejected. It is light, but German quality is clearly below Whisper.
- **Ollama:** rejected for speech. It serves text models, not Whisper. It stays the **Babelfish** path for a later summary of a **Transcript**.

## Evidence

The decision rests on a manual test on 2026-12-09 with whisper.cpp built from source with CUDA (sm_86) on an i7-12700K with an RTX 3080 (10 GB). The input was a 15.1 s German recording from the user's microphone, 16 kHz mono, with Franconian slang in it.

| | GPU (CUDA) | CPU only (`-t 8`) |
|---|---|---|
| Model | `large-v3-turbo` q5_0 | `large-v3-turbo` q5_0 |
| Time incl. model load | 1.0 s | 7.2 s |
| Memory | 574 MB VRAM, about 640 MB RAM | about 1.1 GB RAM |
| Result | every word right, with punctuation and capitals | words right except one split compound, but no punctuation and all lower case |

One 15 s sample says little about an hour. Model load is a large share of these times. The test does not explain why the CPU run lost punctuation and capitals. A longer recording on both paths, and a run with `small` on the CPU, should come before the *fast* model is the default for computers without a GPU. A second run on 2026-12-09 with the language set (`-l de` or `-l auto`) gave punctuation and capitals on the CPU for both `small` q5_1 (2.7 s) and `large-v3-turbo` (8.2 s); the details are in ticket 04 of the spec. A longer recording is still open.

## Consequences

- The `calling` engine gains a capture tap on the microphone after the mic chain and on the remote stream. Both are resampled to 16 kHz mono i16 into memory buffers, on one clock, capped at four hours per side.
- The speech run is a background job off the **Hub** tick. It transcribes each side, merges the segments by time, stores the **Transcript**, and drops the buffers.
- CUDA is a cargo feature. A build without it runs on the CPU. The CUDA build needs the CUDA toolkit at build time and an NVIDIA driver at run time. Vulkan, Metal, and other backends of whisper.cpp are not covered here.
- Model files are fetched from Hugging Face over HTTPS, checked against a fixed hash, and kept in the folder the user picks in **Settings** (default: the **Hub**'s user data directory). A model file already on disk can be used in place, once its hash matches. They are not part of a **HubBackup**.
- Automated tests use a stand-in transcriber and never load a model. A ticket that promises a readable German **Transcript** is not done until a person has read the **Transcript** of a real **Call**.
- A **MeetingStage** gets no **Transcript**: its audio plays in Chromium, out of the **Hub**'s reach. SIP gets one once rvoip carries audio.
