---
name: tdd
description: Test-driven development. Use when the user wants to build features or fix bugs test-first, mentions "red-green-refactor", or wants integration tests.
---

# Test-Driven Development

TDD is the red → green loop. This skill is the reference that makes that loop produce tests worth keeping: what a good test is, where tests go, the anti-patterns, and the rules of the loop. Every section applies on every cycle: consult them before and during the loop, not after.

When exploring the codebase, read `GLOSSARY.md` (if it exists) so test names and interface vocabulary match the project's domain language, and respect ADRs in the area you're touching.

## What a good test is

Tests verify behavior through public interfaces, not implementation details. Code can change entirely; tests shouldn't. A good test reads like a specification: "user can checkout with valid cart" tells you exactly what capability exists, and it survives refactors because it doesn't care about internal structure.

See [tests.md](tests.md) for examples and [mocking.md](mocking.md) for mocking guidelines.

## Seams: where tests go

A **seam** is the public boundary you test at: the interface where you observe behavior without reaching inside. Tests live at seams, never against internals.

**Test only at pre-agreed seams.** Before writing any test, write down the seams under test and confirm them with the user. No test is written at an unconfirmed seam. You can't test everything, so agreeing the seams up front is how testing effort lands on the critical paths and complex logic instead of every edge case.

Ask: "What's the public interface, and which seams should we test?" Give each proposed seam a one-line note on what it catches and what it misses.

When the shape of that interface is itself in question (how deep the module is, where the seam belongs, what the interface should expose), call the Skill tool with "codebase-design" for the vocabulary. It is the shared source of the module, interface, depth, seam, adapter, leverage and locality terms, and it is a reference to consult, not a session to run.

## Anti-patterns

- **Implementation-coupled**: mocks internal collaborators, tests private methods, or verifies through a side channel (querying the database instead of using the interface). The tell: the test breaks when you refactor but behavior hasn't changed.
- **Tautological**: the assertion recomputes the expected value the way the code does (`expect(add(a, b)).toBe(a + b)`, a snapshot derived by hand the same way, a constant asserted equal to itself), so it passes by construction and can never disagree with the code. Expected values must come from an independent source of truth: a known-good literal, a worked example, the spec.
- **Mock drift**: a boundary mock returns, raises or writes something the real dependency never would, so the test passes against behaviour that doesn't exist. Take the mock's behaviour from an independent source of truth too: a recorded response, the dependency's docs or types, a contract test.
- **Horizontal slicing**: writing all tests first, then all implementation. Bulk tests verify _imagined_ behavior: you test the _shape_ of things rather than user-facing behavior, the tests go insensitive to real changes, and you commit to test structure before understanding the implementation. Work in **vertical slices** instead: one test → one implementation → repeat, each test a **tracer bullet** that responds to what the last cycle taught you.

## Rules of the loop

- **Red before green.** Write the failing test first, then only enough code to pass it. Don't anticipate future tests or add speculative features.
- **One slice at a time.** One seam, one test, one minimal implementation per cycle.
- **One test command per cycle.** Red and green run `./scripts/cargo-test-one.sh <crate> <test>`, where `<test>` is the full test path (`module::tests::name`); the match is exact. That script fails when the filter matches nothing, even if cargo exits 0. `./scripts/quality-gate.sh` runs once, after the slice is committed.
- **Refactoring is not part of the loop.** It belongs to the review stage (see the `code-review` skill), not the red → green implementation cycle.

## Hard stop (xbabel — never waive)

These are process bugs, not style nits. If any fire, undo and restart the cycle:

1. **No RED evidence** — you edited production code without a compile error or failing test run in this cycle.
2. **Bulk / fat test** — one test asserts place + mute + hangup + quiet hours + meeting borrow (or similar). Split; one behavior per test.
3. **Throughput pressure** — user said finish many tickets / «mach weiter» / «zu Ende». Still one RED→GREEN at a time.
4. **Tautology** — assertion that cannot fail (`a || !a`, expect equal to a recomputation of the same formula).
5. **Catch-up coding** — you notice you shipped implementation first: delete or revert the speculative production change, leave the failing test, then GREEN properly.
6. **Empty filter** — the test command exited 0 and no `test result` line shows a pass count above zero (`0 passed` with `filtered out`). That cycle is still red. Re-run through `./scripts/cargo-test-one.sh`.
7. **Generated bulk** — a script that inserts many tests and methods in one run. That is horizontal slicing. One cycle adds one test and the code that makes that test pass.
