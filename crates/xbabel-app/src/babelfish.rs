//! Links `xbabel-babelfish` into the Hub binary until Settings / UI / `--mcp` tickets wire it.

use xbabel_babelfish::FakeBabelfishLlm;

#[allow(dead_code)]
fn ensure_fake_llm_available() -> FakeBabelfishLlm {
    FakeBabelfishLlm
}
