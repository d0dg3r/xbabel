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

    pub(crate) fn set_personen_text(&mut self, text: &str) {
        self.personen_text = text.to_string();
    }

    pub(crate) fn set_neuer_chat_text(&mut self, text: &str) {
        self.neuer_chat_text = text.to_string();
    }

    pub(crate) fn set_shared_text(&mut self, text: &str) {
        self.shared_text = text.to_string();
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
}
