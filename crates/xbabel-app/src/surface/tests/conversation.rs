use super::*;

fn lines(n: usize) -> String {
    (1..=n).map(|i| format!("Zeile {i}")).collect::<Vec<_>>().join("\n")
}

#[test]
fn a_message_folds_after_twelve_rendered_lines() {
    assert_eq!(stream_message_fold().max_lines, 12);
    assert!(!stream_message_folds(&lines(12)));
    assert!(stream_message_folds(&lines(13)));
}
