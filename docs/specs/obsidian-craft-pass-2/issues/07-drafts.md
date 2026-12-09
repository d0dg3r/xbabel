# 07: Drafts

**What to build:** **Drafts** opens with a header like the other sections: `FileText` icon, the localized title, and a count pill of the **DraftProposal**s in the active **Context**. The **Context** filter note is muted text instead of link colour. With no **DraftProposal**, the list shows the calm icon empty state. The preview card is only as tall as its content.

**Blocked by:** 02

**Status:** ready-for-agent

**Touches:** `crates/xbabel-app/src/ui_drafts.rs`, `crates/xbabel-app/src/surface/drafts.rs`, `crates/xbabel-app/src/controller/drafts.rs`

- [ ] **Hub** (Drafts header): localized title and the count of **DraftProposal**s in the active **Context**.
- [ ] **Hub** (Drafts empty state): a localized sentence while there is no **DraftProposal**, `None` otherwise.
- [ ] **`surface`**: the filter note uses the muted text role; the preview card does not stretch to the column height.
- [ ] `crates/xbabel-app/src/ui_drafts.rs` renders the header, the muted note, the empty state, and the content-height preview.
- [ ] The allowlist rows of ticket 02 for **Drafts** are removed.
- [ ] `./scripts/check-agent-guardrails.sh` and `./scripts/quality-gate.sh` are green.
