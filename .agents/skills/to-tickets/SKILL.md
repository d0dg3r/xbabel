---
name: to-tickets
description: Break a plan, spec, or the current conversation into a set of tracer-bullet tickets, each declaring its blocking edges, published to the configured tracker (edges as text in one file per ticket locally, or native blocking links on a real tracker).
disable-model-invocation: true
---

# To Tickets

Break a plan, spec, or conversation into a set of **tickets**: tracer-bullet vertical slices, each declaring the tickets that **block** it.

The issue tracker and triage label vocabulary should have been provided to you. If not, tell the user to run `/setup-matt-pocock-skills`.

## Process

### 1. Gather context

Work from whatever is already in the conversation context. If the user passes a reference (a spec path, an issue number or URL) as an argument, fetch it and read its full body and comments.

### 2. Probe existing ticket SoT (hard stop)

For the feature slug you are about to ticket, run the probe in `docs/agents/issue-tracker.md` (**One `issues/` set per slug**): primary checkout, `feat/<slug>` (local + `origin`), and open PRs for that head.

**Done when** you can state one of:

- **No tickets yet** → continue drafting.
- **Tickets exist, some open** → resume that set (status + blockers); do not invent a parallel renumbered graph.
- **All tickets `done`** → stop publishing; tell the user to finish/PR or start the next Wave/spec instead of re-cutting.

### 3. Explore the codebase (optional)

If you have not already explored the codebase, do so to understand the current state of the code. Ticket titles and descriptions should use the project's domain glossary vocabulary, and respect ADRs in the area you're touching.

Look for opportunities to prefactor the code to make the implementation easier. "Make the change easy, then make the easy change."

### 4. Draft vertical slices

Break the work into **tracer bullet** tickets.

<vertical-slice-rules>

- Each slice cuts a narrow but COMPLETE path through every layer (schema, API, UI, tests): vertical, NOT a horizontal slice of one layer
- A completed slice is demoable or verifiable on its own
- Each slice is sized to fit in a single fresh context window
- Any prefactoring should be done first
- When the spec limits a change with «only» (only this secret, only this card), the checkbox names the neighbouring value that stays unchanged
- Rail membership is the sections `HubController::area_rail` returns on the integration tip. A ticket that states a rail order quotes every one of those sections. A shipped section absent from the order stops the ticket
- When a ticket splits a section, every control that section shows today is named in a checkbox: it stays, or it moves

</vertical-slice-rules>

Give each ticket its **blocking edges**: the other tickets that must complete before it can start. A ticket with no blockers can start immediately.

**Wide refactors are the exception to vertical slicing.** A **wide refactor** is one mechanical change (rename a column, retype a shared symbol) whose **blast radius** fans across the whole codebase, so a single edit breaks thousands of call sites at once and no vertical slice can land green. Don't force it into a tracer bullet; sequence it as **expand–contract**. First expand: add the new form beside the old so nothing breaks. Then migrate the call sites over in batches sized by blast radius (per package, per directory), each batch its own ticket blocked by the expand, keeping CI green batch to batch because the old form still exists. Finally contract: delete the old form once no caller remains, in a ticket blocked by every migrate batch. When even the batches can't stay green alone, keep the sequence but let them share an integration branch that all block a final integrate-and-verify ticket; green is promised only there.

### 5. Quiz the user

Present the proposed breakdown as a numbered list. For each ticket, show:

- **Title**: short descriptive name
- **Blocked by**: which other tickets (if any) must complete first
- **Touches**: production paths likely edited (for `/implement-spec` hot-file serialisation)
- **What it delivers**: the end-to-end behaviour this ticket makes work

Ask the user:

- Does the granularity feel right? (too coarse / too fine)
- Are the blocking edges correct: does each ticket only depend on tickets that genuinely gate it?
- Should any tickets be merged or split further?
- Do `Touches` look right for parallel safety?

Iterate until the user approves the breakdown.

### 6. Publish the tickets to the configured tracker

Publish the approved tickets. **How** depends on the tracker `/setup-matt-pocock-skills` configured; the tickets are the same either way, only the shape of the blocking edges changes:

- **Local files** → write one file per ticket under `.scratch/<feature-slug>/issues/<NN>-<slug>.md`, numbered from `01` in dependency order (blockers first). Each file's "Blocked by" lists the numbers/titles it depends on. Use the per-ticket file template below: one ticket per file, never a single combined file.
- **A real issue tracker (GitHub, Linear, …)** → publish one issue per ticket in dependency order (blockers first) so each ticket's blocking edges can reference real identifiers. Use the platform's native blocking relationship where it has one; otherwise set each ticket's "Blocked by" to the blocking issues. If the source was an existing issue, make each ticket its sub-issue (tracker doc's operation). Apply the `ready-for-agent` triage label unless instructed otherwise; the tickets are agent-grabbable by construction.

Work the **frontier**: any ticket whose blockers are all done. For a purely linear chain that means top to bottom.

Do NOT close or modify any parent issue.

<local-ticket-template>

# <NN>: <Ticket title>

**What to build:** the end-to-end behaviour this ticket makes work, from the user's perspective, not a layer-by-layer implementation list.

**Blocked by:** the numbers/titles of the tickets that gate this one, or "None (can start immediately)".

**Touches:** comma-separated production paths this slice is expected to edit (e.g. `crates/xbabel-app/src/surface.rs`, `crates/xbabel-app/src/ui_drafts.rs`). `/implement-spec` serialises tickets that share a path.

**Status:** ready-for-agent

- [ ] Hub-named criterion: observable on HubController / Hub UI (name the Hub behaviour) — or name the `surface` geometry seam when the Spec/ADR sets that seam
- [ ] When the Hub shows a time, color, or other value a Provider already stores, the checkbox names that Provider crate and `Touches` lists its file. The headless test reads that stored value
- [ ] Session-attach criterion, when the slice wires a live **Session**: name the attach call. The headless test drives that attach, not only the fetch helper
- [ ] Provider-only criterion (if any): name the Provider explicitly, not the Hub
- [ ] Headless test at the seam each checkbox names
- [ ] If the slice names content max-measure: assert **cap** semantics (fill width capped by the measure token), not only the literal pixel constant
- [ ] Rail order, when the slice states one: quote every section `HubController::area_rail` already returns on the integration tip
- [ ] Split section, when the slice divides one: name every control that section shows today, and whether it stays or moves

Use `GLOSSARY.md` terms (`Conversation`, `Channel`, …). Do not write casual «thread» when you mean Conversation or Channel.

In this repo tickets live under `docs/specs/<feature-slug>/issues/`, not `.scratch/`.

</local-ticket-template>

<issue-template>

## Parent (optional)

The parent issue's title followed by its reference on the tracker.

## What to build

The end-to-end behaviour this ticket makes work, from the user's perspective, not layer-by-layer implementation.

## Acceptance criteria

- [ ] Hub-named criterion tested on HubController / Hub UI (when the story names the Hub)
- [ ] When the Hub shows a time, color, or other value a Provider already stores, the checkbox names that Provider crate. The headless test reads that stored value
- [ ] Session-attach criterion, when the slice wires a live **Session**: name the attach call. The headless test drives that attach, not only the fetch helper
- [ ] Provider-only criterion names the Provider explicitly (when applicable)
- [ ] Headless test at the seam each checkbox names
- [ ] Rail order, when the slice states one: quote every section `HubController::area_rail` already returns on the integration tip
- [ ] Split section, when the slice divides one: name every control that section shows today, and whether it stays or moves

Use glossary terms; do not write casual «thread» for Conversation/Channel.

## Blocked by

- A reference to each blocking ticket, or "None (can start immediately)". Omit this section when blockers were set as native edges.

</issue-template>

In either form, avoid specific file paths or code snippets: they go stale fast. Exception: if a prototype produced a snippet that encodes a decision more precisely than prose can (state machine, reducer, schema, type shape), inline it and note briefly that it came from a prototype. Trim to the decision-rich parts, not a working demo, just the important bits.
