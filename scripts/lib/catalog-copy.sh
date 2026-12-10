#!/usr/bin/env bash
# Zweck: Glossar-Regeln für die Sätze des InterfaceLanguage-Katalogs.
# Aufruf: source scripts/lib/catalog-copy.sh; catalog_copy_violations <katalog-ordner>
#         Exit 1 und Treffer auf stdout, wenn eine Regel greift; sonst Exit 0, keine Ausgabe.
# Kontext: check-agent-guardrails.sh («InterfaceLanguage catalog copy»),
#          scripts/test-guardrail-catalog-copy.sh beweist es auf Fixtures.

catalog_copy_violations() {
  local catalog="$1" found=0 hits
  # Der Katalog ist ein Ordner. Fehlt er, ist das ein Fehler, kein stilles Überspringen.
  if [[ ! -d "$catalog" ]]; then
    echo "Catalog directory missing: $catalog"
    return 1
  fi
  # Glossary: Conversation, not Thread, in catalog sentences.
  if hits="$(rg -n '"[^"]*Thread[^"]*"' "$catalog")"; then
    echo "Catalog string says Thread (use Conversation):"
    echo "$hits"
    found=1
  fi
  # Glossary: DraftProposal. New settings_*draft* methods name the proposal.
  if hits="$(rg -n 'fn settings_[a-z0-9_]*draft[a-z0-9_]*' "$catalog" | rg -v 'draft_proposal')"; then
    echo "Catalog method uses draft without proposal (use DraftProposal):"
    echo "$hits"
    found=1
  fi
  return "$found"
}
