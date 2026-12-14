# 03: Error copy follows the InterfaceLanguage

**What to build:** The missing chat **Provider** text comes from the catalog; `ProviderError::unsupported` is neutral and shown in the **InterfaceLanguage**; a guardrail freezes the German `ProviderError::new` literals in the Hub controller (C6). See [spec](../spec.md).

**Blocked by:** None (can start immediately).

**Touches:** `crates/xbabel-core/src/contracts.rs`, `crates/xbabel-app/src/controller/chats/*.rs`, `crates/xbabel-app/src/controller/interface_language/copy_hub_2.rs`, `scripts/check-agent-guardrails.sh`

**Status:** done

- [x] The ten «Kein Chat-Provider» literals call `settings_chat_provider_missing`.
- [x] `ProviderError::unsupported` writes `unsupported: <operation>`; the catalog shows it in German and English.
- [x] Guardrail with today's German literals frozen.

## Comments

Done. The ten literals use `chat_provider_missing(interface_language)` (a free function, so the **Provider** list borrow stays). `ProviderError::unsupported` writes `unsupported: <operation>` (`UNSUPPORTED_PREFIX`); `catalog_shown_message` shows «nicht unterstützt: …» / «not supported: …». Guardrail «German Provider text in the Hub controller» with 18 frozen lines in `scripts/guard-allowlists/german-provider-errors.txt`. Tests RED against the old texts.
