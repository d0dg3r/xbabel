# Feature Spec: Settings Hub Text Size

**Status:** done

## Problem Statement

**Settings** titles the Hub card «Sprache & Darstellung», but the card only holds the **InterfaceLanguage** and the Jitsi base URL. The **Hub** always draws title, body, and meta at 20, 14, and 12 px. There is no way to make that type larger. Dark mode, Inter, and gold stay as they are (ADR-0017). A **MeetingStage** stays the provider's own page.

## Solution

The same card gains a **HubTextSize** choice with two steps, «Standard» and «Grösser». «Standard» keeps today's sizes. «Grösser» lifts title, body, and meta together by 2 px, to 22, 16, and 14. The choice is saved with the Hub configuration, applies immediately, and returns on the next launch. A missing or unknown value is «Standard». The operating system's text size is not consulted. Fixed one-off sizes, icons, color dots, the window, the rail, and the column widths stay. Text that no longer fits wraps or scrolls inside the existing column. A **HubBackup** carries the choice because it is Hub configuration, and an import restores it.

## User Stories

1. As a user, I want the Hub card «Sprache & Darstellung» to offer a text size, so that the title matches what the card can change.
2. As a user, I want exactly two steps, «Standard» and «Grösser», so that I am not offered a size smaller than today's **Hub**.
3. As a user, I want «Standard» to keep title, body, and meta at 20, 14, and 12 px, so that the **Hub** I already know stays the same.
4. As a user, I want «Grösser» to draw title, body, and meta at 22, 16, and 14 px, so that the type is one visible step larger.
5. As a user, I want the gap between title and body to stay 6 px on both steps, so that the hierarchy does not collapse.
6. As a user, I want the gap between body and meta to stay 2 px on both steps, so that meta stays quieter than body.
7. As a user, I want title, body, and meta to change together, so that I do not tune three sizes.
8. As a user, I want one **HubTextSize** for the whole **Hub**, so that **Work** and **Personal** do not diverge.
9. As a user, I want the choice to apply immediately, so that the card I am looking at already shows the new size.
10. As a user, I want no extra save button, so that the card stays within the one filled gold button on the front surface (ADR-0017).
11. As a user, I want choosing the step that is already active to change nothing, so that a second click is not a toggle.
12. As a user, I want the active step marked, so that I can see which size is in force.
13. As a user, I want the choice saved in the Hub configuration, so that the next launch opens at the same size.
14. As a user, I want a configuration with no **HubTextSize** to open at «Standard», so that an older configuration still loads.
15. As a user, I want an unknown stored value to open at «Standard», so that there is no third state.
16. As a user, I want the operating system's text size left unused, so that the **Hub** does not change size because the desktop did.
17. As a user, I want **HubTextSize** to stay put when I change the **InterfaceLanguage**, so that language and size are separate choices.
18. As a user, I want the **InterfaceLanguage** to stay put when I change **HubTextSize**, so that a larger **Hub** does not switch language.
19. As a user, I want the German control to read «Schriftgrösse», «Standard», and «Grösser», so that the labels use Swiss spelling.
20. As a user, I want the English control to read "Text size", "Standard", and "Larger", so that the labels match the active **InterfaceLanguage**.
21. As a user, I want the card title to stay «Sprache & Darstellung» in German and "Language & appearance" in English, so that the card is not renamed.
22. As a user, I want the control on that existing card, so that text size does not become a new **Settings** area.
23. As a user, I want search for «Schriftgrösse» to hit this field while German is active, so that I can jump to it the way I jump to «Sprache».
24. As a user, I want search for "Text size" to hit this field while English is active, so that the English label is findable.
25. As a user, I want that hit to open the Hub area and mark the field, so that the search lands on the control.
26. As a user, I want search to use the label of the active **InterfaceLanguage**, so that the inactive language's label is not a second hit.
27. As a user, I want rail labels, page titles, and body copy that use title, body, or meta to follow the step, so that the **Hub** is one size.
28. As a user, I want a fixed one-off size, such as initials drawn at 11 px, to stay at that size, so that a badge does not inherit the step.
29. As a user, I want icons to stay the same pixel size, so that glyphs are not scaled with the type.
30. As a user, I want a **CalendarSource** color dot to stay the same size, so that source color is not a text size.
31. As a user, I want a **MeetingStage** to keep the provider's own page and its own type, so that a larger **Hub** does not restyle the meeting.
32. As a user, I want the window size to stay, so that «Grösser» does not resize the frame.
33. As a user, I want the rail width to stay, so that the shell geometry is unchanged.
34. As a user, I want column widths to stay, so that the layout contract is unchanged.
35. As a user, I want a label that no longer fits to wrap onto the next line, so that it is not clipped.
36. As a user, I want overflow to scroll inside the existing column, so that text is not pushed outside the window.
37. As a user, I want a **HubBackup** to include the **HubTextSize**, so that a sealed copy remembers how large the **Hub** was.
38. As a user, I want an import to restore that step, so that the **Hub** comes back at the size in the backup.
39. As a user, I want an import of a backup that has no **HubTextSize** to resolve to «Standard», so that an older backup still opens.
40. As a user, I want dark mode, Inter, and gold to stay, so that this choice does not open a theme, a font, or an accent.
41. As a user, I want no density control, so that the shell density from ADR-0017 stays a design decision.
42. As a user, I want no system dialog, so that the choice is made on the card.

## Implementation Decisions

- **One seam, the Hub controller.** It exposes the active **HubTextSize**, the action that sets it, the control copy in the active **InterfaceLanguage**, the title, body, and meta sizes in px for the active step, and the **Settings** search hit for the field. The GPUI shell draws the control on the existing Hub card and applies those three sizes wherever it already uses title, body, or meta. The shell does not choose the pixel step, does not read the operating system text size, and does not resize the window, the rail, or the columns.
- **Steps.** «Standard» is title 20, body 14, meta 12. «Grösser» is title 22, body 16, meta 14. Setting the step that is already active writes nothing new. Setting the other step saves it and the next read returns it. There is no third step and no size below «Standard».
- **Persistence.** The value lives on the Hub configuration beside the **InterfaceLanguage**. A missing value and a value that is neither step resolve to «Standard». An older configuration without the field still loads. The operating system text size is never an input. Changing **InterfaceLanguage** leaves **HubTextSize** in place, and changing **HubTextSize** leaves **InterfaceLanguage** in place.
- **Control.** The card title stays. German copy is «Schriftgrösse», «Standard», «Grösser». English copy is "Text size", "Standard", "Larger". The active step is marked. No second filled gold button is added (ADR-0017). No save button and no system dialog.
- **What follows the step.** Title, body, and meta follow it everywhere the **Hub** already uses those roles, including the **Settings** card itself. A size that is not one of those three roles stays, including fixed one-off text, icons, and **CalendarSource** color dots. A **MeetingStage** is not resized and is not restyled.
- **Geometry.** The window, the rail width, and the column widths are not outputs of this choice. A label that does not fit wraps. Overflow scrolls in the column that already scrolls.
- **Search.** The field label is «Schriftgrösse» or "Text size" in the active **InterfaceLanguage**. Search matches that label the same way it matches «Sprache». Choosing the hit opens the Hub area and marks the field.
- **HubBackup.** Create copies the Hub configuration, so the stored **HubTextSize** is inside the sealed backup. Import restores that value through the same resolve rule. A backup with no **HubTextSize** resolves to «Standard». Sealing, the passphrase, and which other records a backup holds stay as they are.
- **No new ADR.** Dark mode, Inter, gold, and a single filled gold button stay (ADR-0017). No token is written to plain config, logs, or SQLite (ADR-0004, ADR-0018).

## Testing Decisions

A good test asserts what the Hub controller returns and what the Hub configuration holds after a set, a reload, a search choice, and a **HubBackup** import. It does not render GPUI, does not launch Chromium, and does not treat the shell, a window size, or the operating system text scale as a second public seam.

The only seam is the Hub controller, exercised the same way **InterfaceLanguage** and **Settings** search are already tested.

Cover at least: a fresh controller reports «Standard» and the sizes 20, 14, and 12; setting «Grösser» reports that step and the sizes 22, 16, and 14, and the configuration holds it; setting «Standard» again restores 20, 14, and 12; setting the step that is already active leaves the configuration unchanged; a reload of a configuration with no **HubTextSize** is «Standard»; a reload of an unknown value is «Standard»; a saved «Grösser» is «Grösser» on the next boot; the control copy is «Schriftgrösse» / «Standard» / «Grösser» in German and "Text size" / "Standard" / "Larger" in English; changing language leaves the step, and changing the step leaves the language; search for the active label hits the field and choosing that hit opens the Hub area with the field marked; the inactive language's label is not required to hit; a **HubBackup** of a «Grösser» configuration imports back to «Grösser»; a backup with no **HubTextSize** imports to «Standard».

Shell drawing follows the controller's three sizes. It is not a second automated seam.

## Out of Scope

- A light theme, another font, or another accent color. ADR-0017 keeps dark mode, Inter, and gold.
- A user-chosen density, or a size smaller than «Standard».
- Following the operating system's text size.
- A separate **HubTextSize** per **Context**.
- Scaling icons, **CalendarSource** color dots, or any text that is not title, body, or meta.
- Restyling a **MeetingStage**, a Teams sign-in window, or any provider page.
- Changing the window size, the rail width, or the column widths.
- Call devices, notification sounds, autostart, which section opens on launch, sync interval, and time zone.
- A new **Settings** area, a save button, or a system dialog.

## Further Notes

- Glossary: **HubTextSize** (the single text size of the **Hub**, standard or one step larger, shared by title, body, and meta; not the **InterfaceLanguage**; does not size a **MeetingStage**), **Settings**, **InterfaceLanguage**, **HubBackup**, **MeetingStage**, **CalendarSource**, **Context**.
- ADR-0017: dark mode, Inter, gold as the only brand accent, at most one filled gold button on the front surface. ADR-0004 and ADR-0018: secrets stay in the OS keyring; Teams tokens stay off plain disk.
- This is program step 3 after [`settings-account-sources`](../settings-account-sources/spec.md). Later, each its own spec: (4) **HubCallDevices** ([`settings-hub-call-devices`](../settings-hub-call-devices/spec.md)), (5) notifications, (6) startup, (7) sync interval and time zone. The reference surfaces are [`hub-reference-surfaces`](../hub-reference-surfaces/spec.md).
- `docs/HANDOFF.md` is not the work list.
