//! Die Sprache als Argument des Seeders: `de` oder `en`, ohne Argument `de`.

use xbabel_screenshot_seeder::SeedLanguage;

#[test]
fn seed_language_without_an_argument_is_german() {
    assert_eq!(SeedLanguage::from_arg(None), Ok(SeedLanguage::De));
}

#[test]
fn seed_language_reads_en_and_de() {
    assert_eq!(SeedLanguage::from_arg(Some("en")), Ok(SeedLanguage::En));
    assert_eq!(SeedLanguage::from_arg(Some("de")), Ok(SeedLanguage::De));
}

#[test]
fn seed_language_refuses_an_unknown_language() {
    assert!(SeedLanguage::from_arg(Some("fr")).is_err());
}
