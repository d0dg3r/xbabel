# Spike — Today loop (throwaway)

PROTOTYPE. Not production. Three structural layouts of **Today**, the focused stream, and an optional rail, so the day loop can run without starting in the messenger shell.

Question: what should **Today**, the focused stream, and an optional rail look like?

Verdict: **C Begleiter** won. No rail. **Today** is interrupt, agenda film, then reply rows. Opening a row keeps a compact **Today** companion beside the stream. See [ADR-0044](../../docs/adr/0044-today-loop-layout-is-companion.md).

Behaviour is settled in [ADR-0043](../../docs/adr/0043-today-is-the-hub-loop.md). This spike only asked about layout. The older **Today** columns spike is [today-variants](../today-variants/README.md) (clone baseline, not the answer).

```bash
xdg-open spikes/today-loop/index.html
```

Switch with the gold bar, `←` `→`, or `?variant=A|B|C`. The monospace block is prototype state, not part of the layout.

| Variant | Structure |
|---------|-----------|
| **A Blatt** | No rail. **Today** is one scrolling sheet. Opening a row replaces the sheet with the stream. Browse jobs live in the title-bar «Go» menu and the **Command Palette**. |
| **B Leiste** | Quiet icon rail stays as secondary navigation. **Today** puts the reply-needed list first; the day sits in a side pane. The stream replaces **Today**; the browse list does not sit beside it. |
| **C Begleiter** | No rail. **Today** is an interrupt band, an agenda film, then reply rows. Opening a row keeps a compact **Today** companion beside the stream. |

Walk the loop: first glance → open a reply-needed row → reply in the stream → return to **Today**. Ring a **Call** while a stream is open; hangup returns to that stream.

Fixture mention/reply rows are invented. Production list rows still have no **Provider** mention field.
