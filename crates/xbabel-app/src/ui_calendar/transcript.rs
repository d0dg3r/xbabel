/// Text that belongs in the open transcript.
/// A Teams soft-delete keeps the line for undo, but the old body must not stay on screen.
pub(crate) fn transcript_line(deleted: bool, edited: bool, body: &str) -> Option<String> {
    if deleted {
        return None;
    }
    if edited {
        Some(format!("{body} (bearbeitet)"))
    } else {
        Some(body.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_deleted_teams_message_drops_out_of_the_transcript() {
        assert!(transcript_line(true, false, "alter text").is_none());
        assert_eq!(transcript_line(false, false, "hi").as_deref(), Some("hi"));
    }
}
