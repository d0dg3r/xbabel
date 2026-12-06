/// **Personen**, **Neuer Chat**, and the field Chats, Calls, and the cockpit share.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) struct PeopleSearch {
    personen_text: String,
    neuer_chat_text: String,
    shared_text: String,
}

#[cfg_attr(not(test), allow(dead_code))]
impl PeopleSearch {
    pub(crate) fn new() -> Self {
        Self {
            personen_text: String::new(),
            neuer_chat_text: String::new(),
            shared_text: String::new(),
        }
    }

    pub(crate) fn personen_text(&self) -> &str {
        &self.personen_text
    }

    pub(crate) fn neuer_chat_text(&self) -> &str {
        &self.neuer_chat_text
    }

    pub(crate) fn shared_text(&self) -> &str {
        &self.shared_text
    }

    pub(crate) fn set_personen_text(&mut self, text: &str) -> Option<String> {
        note_changed_text(&mut self.personen_text, text)
    }

    pub(crate) fn set_neuer_chat_text(&mut self, text: &str) -> Option<String> {
        note_changed_text(&mut self.neuer_chat_text, text)
    }

    /// `Some` trimmed query when the text changed and is not blank. The same text asks for nothing.
    pub(crate) fn set_shared_text(&mut self, text: &str) -> Option<String> {
        note_changed_text(&mut self.shared_text, text)
    }

    /// Focus keeps the shared text and does not ask for another search.
    pub(crate) fn focus_shared(&mut self) {}
}

fn note_changed_text(slot: &mut String, text: &str) -> Option<String> {
    if *slot == text {
        return None;
    }
    *slot = text.to_string();
    let trimmed = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::PeopleSearch;

    #[test]
    fn personen_and_neuer_chat_keep_their_own_texts() {
        let mut search = PeopleSearch::new();
        search.set_personen_text("Ada");
        search.set_neuer_chat_text("Bea");
        search.set_shared_text("Cam");

        assert_eq!(search.personen_text(), "Ada");
        assert_eq!(search.neuer_chat_text(), "Bea");
        assert_eq!(search.shared_text(), "Cam");
    }

    #[test]
    fn one_shared_text_change_asks_for_one_search() {
        let mut search = PeopleSearch::new();
        assert_eq!(search.set_shared_text(" Ada "), Some("Ada".to_string()));
        assert_eq!(search.set_shared_text(" Ada "), None);
        assert_eq!(search.set_shared_text("Bea"), Some("Bea".to_string()));
    }

    #[test]
    fn focus_does_not_ask_for_another_shared_search() {
        let mut search = PeopleSearch::new();
        assert_eq!(search.set_shared_text("Ada"), Some("Ada".to_string()));
        search.focus_shared();
        assert_eq!(search.shared_text(), "Ada");
        assert_eq!(search.set_shared_text("Ada"), None);
    }

    #[test]
    fn personen_and_neuer_chat_each_ask_once_without_touching_the_shared_text() {
        let mut search = PeopleSearch::new();
        assert_eq!(search.set_shared_text("Cam"), Some("Cam".to_string()));
        assert_eq!(search.set_personen_text(" Ada "), Some("Ada".to_string()));
        assert_eq!(search.set_neuer_chat_text("Bea"), Some("Bea".to_string()));
        assert_eq!(search.set_personen_text(" Ada "), None);
        assert_eq!(search.set_neuer_chat_text("Bea"), None);
        assert_eq!(search.personen_text(), " Ada ");
        assert_eq!(search.neuer_chat_text(), "Bea");
        assert_eq!(search.shared_text(), "Cam");
        assert_eq!(search.set_shared_text("Cam"), None);
    }
}
