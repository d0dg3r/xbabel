# 10: One character for Chinese and Japanese names

**What to build:** The avatar of a name that starts with a CJK ideograph shows that one character.

**Blocked by:** None (can start immediately)

**Touches:** `crates/xbabel-app/src/surface/avatar.rs`, `crates/xbabel-app/src/surface/tests/avatar.rs`

**Status:** ready-for-agent

**Upstream:** `ed62562d`

- [ ] `surface` monogram: «王小明» gives «王», and «王小明 (David)» gives «王».
- [ ] `surface` monogram: characters of the CJK extension planes count too.
- [ ] `surface` monogram: names in Latin, Cyrillic, and Hangul letters, phone numbers («#»), and names without letters («?») are unchanged. «David 王» stays «D王».
- [ ] Headless test at the seam each checkbox names.
