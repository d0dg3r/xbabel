use xbabel_babelfish::{BabelfishLlm, FakeBabelfishLlm};

#[test]
fn fake_summarize_returns_deterministic_body() {
    let llm = FakeBabelfishLlm;
    let body = llm
        .summarize("Alice: ship Friday\nBob: ack")
        .expect("fake summarize");

    assert_eq!(body, "[fake-summary] Alice: ship Friday\nBob: ack");
}

#[test]
fn fake_translate_returns_deterministic_body() {
    let llm = FakeBabelfishLlm;
    let body = llm
        .translate("Ship on Friday", "de-CH")
        .expect("fake translate");

    assert_eq!(body, "[fake-translate:de-CH] Ship on Friday");
}
