# 10: A companion widget body sized by its slot

**What to build:** Calls draws as fast under the synthetic **Call** load as before the in-call chat fix of 2026-12-11. That fix (5b4bc1cc8) made every companion widget body a flex column, so that the **In-Call-Chat** composer stays in view; since then the layout measures the content of every docked widget («Mails», «Calendar», **In-Call-Chat**) to size it, and Calls draws at p50 12–14 ms and p95 20.7 ms instead of p50 5.4 ms and p95 11.3 ms. A widget body now follows its slot: in a slot of fixed height (the bottom slot, or a single widget on the right) the body fills the slot without measuring its content; in a slot as tall as its content (two widgets on the right) the body is as tall as its content, as before 5b4bc1cc8. See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-app/src/ui_call_cockpit/chat_column.rs`, `crates/xbabel-app/src/ui_call_cockpit/widgets.rs`, `crates/xbabel-app/src/ui_call_cockpit/dial.rs`

**Status:** done

- [x] Layout test (`ui_call_cockpit/chat_column.rs`): a widget body in a slot as tall as its content is as tall as its content.
- [x] Layout test: in a slot of fixed height the **In-Call-Chat** composer stays inside a short widget with many lines (the existing test, now with the slot height named).
- [x] `frame-budget.sh --call 3 3`: Calls draw p95 at most 16 ms, quoted under `## Comments` with `/proc/loadavg`.
- [x] A picture of the Calls cockpit under the synthetic **Call** shows «Mails» and «Calendar» with their content and the **In-Call-Chat** composer at the bottom.

## Comments

- 2026-12-11: Found during the acceptance measurement of [06](06-acceptance-and-close.md). Bisect under `frame-budget.sh --call 3 3`, Calls draw p50 / p95 in ms:
  - 751a0bd07 (before 07 and 08): 4.1 / 9.0
  - 4c09ad392 (with 07 and 08, before the cockpit fixes): 5.4 / 11.3
  - 01e3cf70d (shared screen at the stage top): 5.3 / 14.4
  - 5b4bc1cc8 (in-call chat composer): 11.1 / 17.7
  - main cd735dd84: 12.2 / 20.6 and 14.0 / 20.8 (two runs)
- Experiments on main (two rounds each): the body as a plain `div` gives 5.0 / 10.1 but loses the composer fix; a flex body only for the chat gives 7.0 / 12.3; a body filled absolutely in every slot gives 3.5 / 7.9 but leaves «Mails» and «Calendar» on the right empty, because two widgets there take their content height.
- 2026-12-11: Done on `ticket-call-frame-budget-10`.
  - **Change.** `cockpit_widget_body` takes a `WidgetBodyHeight`. `Slot`: the body is `relative`, its content an absolutely placed column of the body's full size, so the layout gives it the slot's height without measuring the content. `Content`: the plain body from before 5b4bc1cc8. `dial.rs` passes `Slot` for the bottom slot and for a single widget on the right (`right_widget_fills`), `Content` for two widgets on the right.
  - **Tests.** `a_widget_body_in_a_slot_as_tall_as_its_content_is_as_tall_as_its_content`, red first (compile: no `WidgetBodyHeight`, two arguments), then green; it fails for a body filled absolutely in every slot, which left the right widgets empty. `the_composer_stays_inside_a_short_chat_widget_with_many_lines` passes with `Slot` and fails with `Content` (checked by changing the test's argument and back).
  - **No unit seam for the cost.** The draw time is measured by `frame-budget.sh --call`, which stays the regression check.
  - **Measurement** (dev profile, owner's desktop, nothing else running but the tail of a build; `/proc/loadavg` before `13.04 16.11 12.32`, after `4.40 12.66 11.42`):

    ```
    section    frames  draw p50  draw p95  draw max  gap p95  gap max
    Today         817      4.5       8.4      11.5      8.6     29.6
    Calendar      989      4.5       9.0      34.3      7.9     14.0
    Chats        1244      3.2       5.5      20.5      5.5     15.1
    Groups       1266      3.0       5.3       8.1      5.8     18.7
    Channels     1291      2.1       3.6       6.0      5.9     12.6
    Personen     1291      1.7       3.1       5.5      5.7     13.9
    Calls         941      4.3       9.7      18.6      8.1     16.1
    Drafts       1277      1.5       2.6       4.1      6.0     77.6
    Settings      741      6.3      10.5      16.4      7.9     14.1
    all          9857      3.1       7.9      34.3      7.4     77.6
    GREEN: draw p95 7.9 ms (budget 16 ms), 0 stalls over 100 ms outside drawing
    ```
  - **Picture.** Taken with `grim` of the Calls cockpit under `XBABEL_SCREEN=call-load`: «Mails» and «Calendar» on the right show their content, the **In-Call-Chat** below the stage ends with its composer, as on main.
