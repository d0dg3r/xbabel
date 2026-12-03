# Coding Standards (review axis)

Read during `/code-review`, not during every implement turn. Mechanical bans belong in `scripts/check-agent-guardrails.sh` and CI — this file is for **judgement calls**.

## Hub seam vs Provider seam

When a ticket or user story names the **Hub** (lists, send, Channel open, Call surface, directory Jump, errors in the shell), the acceptance test must exercise a **HubController / Hub UI** seam. A green Provider-only test does **not** close that checkbox.

Provider-crate tests are fine for pure library behaviour the Hub does not yet expose — but then the ticket checkbox must name the Provider, not the Hub.

## Glossary in prose

Specs and tickets use `GLOSSARY.md` terms (`Conversation`, `Channel`, …). Do not write casual «thread» when you mean Conversation or Channel — reviewers treat that as Spec drift that trains implementers to invent `thread_id`.

Hub UI still has legacy `open_thread` / `OpenThread` names for the open Conversation/Channel view — do not add new `thread_id` fields in `xbabel-core`; renaming the Hub surface is a separate expand–contract.

## Module shape

Prefer deep modules with one reason to change. Splitting a 1k-line Provider file is a judgement call: extract when a clear seam already exists (list vs send vs schedule), not as speculative layering.

## Visible copy

The catalog key is a stable code (`settings_shown_message` matches a code, then returns the active **InterfaceLanguage** sentence). The German sentence is output, not the key. A test that only calls the leaf formatter does not prove the shell path. When the shell shows the sentence, one test calls that display function and expects the English sentence for an English Hub.

An OAuth browser page uses the product name of the **Account** that opened it. A Slack connect page says Slack. A Google Calendar connect page says Google Calendar.

A method that takes **InterfaceLanguage** and returns user-visible text must use that language. Ignoring the parameter (`let _ = language`) while always emitting English is a Spec fail on the review axis, even when a German Hub still "works" by accident.

## Hub shell geometry

A chrome or **Settings** pass that changes how the **Hub** is laid out names the geometry as Hub behaviour: which sections show the Calendar Inspector, which columns exist, and that headings are not truncated by a leftover pane. Colour and type roles alone do not close that story. When the geometry stays put, the Spec says so under Out of Scope. Prefer a `HubController` flag test (e.g. inspector visibility per section) over pixel snapshots.

## Fake transports

Headless fakes are the agreed seam for Teams library work (ADR-0018). Silent `Ok(())` on sync trait methods that claim to mutate observable Hub state is a Spec fail — either drive a transport or fail visibly.
