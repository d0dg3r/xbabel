# Spike: what a screen reader gets from the published UI toolkit on Linux

**Question:** Does `gpui-kit` 0.7.1 (gpui 0.3.8) reach a screen reader on Linux without a patched copy?

**Answer (2026-12-31, X11):** Yes. `./run.sh` starts the probe on its own X server and session bus and reads it over AT-SPI, the interface Orca uses.

| In the code | What arrives |
|---|---|
| `.id()`, `.role(List)`, `.aria_label()` | `list 'Chats'` |
| `.id()`, `.role(ListItem)`, `.aria_selected()`, `.on_click()` | `list item 'Ops'`, selected or not, can be pressed; the press runs the click |
| `.role(Article)` with a label | `article 'Ada, 11:32: hello'` |
| `.id()` and `.on_click()` without a role (most rows and icons of the **Hub** today) | nothing |
| `.role(Button)` without a label | `button ''` |
| plain text as a child | nothing |

Limits seen:

- The tree is built only while a screen reader asks for it, so it costs nothing otherwise.
- A headless test window switches the tree off, and the published toolkit has no way to switch it on. Upstream patched its copy for that. `gpui-kit`'s `.test_support()` reads role, name, state and bounds of an element without the tree.
- Tried on X11 only. The Wayland window of the toolkit has the same adapter; Orca itself was not run.
