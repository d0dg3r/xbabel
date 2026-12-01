# 04: Settings Toggle + Ollama URL/Modell (default aus)

**What to build:** Hub Settings expose Babelfish enabled (default **false**), Ollama base URL, model, and translate default `de-CH` via `#[serde(default)]` config.

**Blocked by:** 02

**Status:** done

- [x] Config fields default off / safe defaults
- [x] Settings UI can toggle and edit URL/model/language
- [x] When disabled, Babelfish UI actions stay hidden
