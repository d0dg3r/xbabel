//! Person merge, mail linking, and person-centric history (ADR-0007).

use crate::domain::{ContextFilter, ContextKind};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Default metadata window for person mail history (~24 months).
pub const MAIL_HISTORY_WINDOW_SECS: i64 = 730 * 24 * 60 * 60;

/// Stable id for a merged **Person**.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PersonId(pub String);

/// Merged real-world identity anchored by normalized emails.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Person {
    pub id: PersonId,
    pub display_name: String,
    pub emails: Vec<String>,
    /// Optional dial targets (`+E164` or `sip:…`), normalized for softphone.
    #[serde(default)]
    pub phones: Vec<String>,
    /// Optional local file path or URL for the person's avatar image.
    #[serde(default)]
    pub image: Option<String>,
}

/// One contact row from an **AddressBookSource** before merge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddressBookEntry {
    pub source_id: String,
    pub display_name: String,
    pub emails: Vec<String>,
    /// Optional dial targets from the source (`TEL`, Graph mobile, …).
    #[serde(default)]
    pub phones: Vec<String>,
    /// Optional local file path or URL for the contact's avatar image.
    #[serde(default)]
    pub image: Option<String>,
    pub context: ContextKind,
}

/// One email synced from a **MailSource**.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MailMessage {
    pub id: String,
    pub source_id: String,
    pub context: ContextKind,
    pub subject: String,
    pub snippet: String,
    pub sent_at_epoch_secs: i64,
    pub from: Vec<String>,
    pub to: Vec<String>,
    pub cc: Vec<String>,
    #[serde(default)]
    pub bcc: Vec<String>,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub attachments: Vec<MailAttachmentMeta>,
}

/// Attachment metadata only (download is later).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MailAttachmentMeta {
    pub name: String,
    pub size_bytes: u64,
    pub content_type: String,
}

/// Normalize an email for merge and linking (trim + lowercase).
pub fn normalize_email(raw: &str) -> String {
    raw.trim().to_ascii_lowercase()
}

/// Normalize a phone / SIP dial target for **Person** storage and softphone dial.
/// `sip:` / `sips:` URIs keep scheme+rest trimmed; other values drop spaces/dashes/parens.
pub fn normalize_phone(raw: &str) -> String {
    let trimmed = raw.trim();
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("sip:") || lower.starts_with("sips:") {
        return trimmed.to_string();
    }
    trimmed
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '+')
        .collect()
}

fn normalize_list(emails: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for email in emails {
        let n = normalize_email(email);
        if n.is_empty() || !seen.insert(n.clone()) {
            continue;
        }
        out.push(n);
    }
    out
}

/// Name, email, and **Context** kept by an explicit local save.
#[derive(Debug, Clone, PartialEq, Eq)]
struct LocalPersonAnchor {
    display_name: String,
    email: String,
    context: ContextKind,
}

#[derive(Debug, Default)]
pub struct PersonMailIndex {
    people: Vec<Person>,
    address_book_entries: Vec<AddressBookEntry>,
    messages: Vec<MailMessage>,
    /// message id -> person ids linked via From/To/Cc
    links: HashMap<String, HashSet<PersonId>>,
    /// Contexts of the **AddressBookSource** entries that merged into each **Person**.
    contexts_by_person: HashMap<PersonId, HashSet<ContextKind>>,
    /// Explicit local saves. They remain when the last **AddressBookSource** entry is gone.
    local_anchors: Vec<LocalPersonAnchor>,
}

impl PersonMailIndex {
    pub fn people(&self) -> &[Person] {
        &self.people
    }

    pub fn address_book_entries(&self) -> &[AddressBookEntry] {
        &self.address_book_entries
    }

    /// Store a **DirectoryPerson**'s name and email as a local **Person** in that **Context**.
    /// Does not add an **AddressBookSource** entry.
    pub fn save_local_person(
        &mut self,
        display_name: &str,
        email: &str,
        context: ContextKind,
    ) -> PersonId {
        let normalized = normalize_email(email);
        if !self
            .local_anchors
            .iter()
            .any(|anchor| anchor.email == normalized)
        {
            self.local_anchors.push(LocalPersonAnchor {
                display_name: display_name.to_string(),
                email: normalized.clone(),
                context,
            });
        }
        self.apply_local_anchors();
        self.recompute_links();
        PersonId(format!("person:{normalized}"))
    }

    fn apply_local_anchors(&mut self) {
        for anchor in self.local_anchors.clone() {
            if let Some(person) = self
                .people
                .iter()
                .find(|person| person.emails.iter().any(|email| email == &anchor.email))
            {
                let id = person.id.clone();
                self.contexts_by_person
                    .entry(id)
                    .or_default()
                    .insert(anchor.context);
                continue;
            }
            let id = PersonId(format!("person:{}", anchor.email));
            self.contexts_by_person
                .entry(id.clone())
                .or_default()
                .insert(anchor.context);
            self.people.push(Person {
                id,
                display_name: anchor.display_name,
                emails: vec![anchor.email],
                phones: Vec::new(),
                image: None,
            });
        }
        self.people
            .sort_by(|left, right| left.id.0.cmp(&right.id.0));
    }

    pub fn ingest_address_book(&mut self, entries: Vec<AddressBookEntry>) {
        self.address_book_entries = entries;
        self.rebuild_people_from_address_book();
    }

    /// Add one **AddressBookSource** entry and merge again. Other entries stay.
    pub fn insert_address_book_entry(&mut self, entry: AddressBookEntry) {
        self.address_book_entries.push(entry);
        self.rebuild_people_from_address_book();
    }

    /// Replace one source's entry that already carries one of `previous_emails`.
    pub fn replace_address_book_entry(
        &mut self,
        source_id: &str,
        previous_emails: &[String],
        entry: AddressBookEntry,
    ) {
        if let Some(existing) = self.address_book_entries.iter_mut().find(|item| {
            item.source_id == source_id
                && item
                    .emails
                    .iter()
                    .any(|email| previous_emails.iter().any(|previous| previous == email))
        }) {
            *existing = entry;
        }
        self.rebuild_people_from_address_book();
    }

    /// Drop one source's entry identified by a normalized email. Other entries stay.
    /// A **Person** identified by remaining mail keeps the **Context** of that mail.
    pub fn remove_address_book_entry(&mut self, source_id: &str, email: &str) {
        let normalized = normalize_email(email);
        let previous_people = self.people.clone();
        self.address_book_entries.retain(|entry| {
            !(entry.source_id == source_id
                && entry
                    .emails
                    .iter()
                    .any(|item| normalize_email(item) == normalized))
        });
        let (people, contexts) = merge_address_book_entries(self.address_book_entries.clone());
        self.people = people;
        self.contexts_by_person = contexts;
        let remaining_mail_emails: HashSet<String> =
            self.messages.iter().flat_map(linkable_addresses).collect();
        let mut present_emails: HashSet<String> = self
            .people
            .iter()
            .flat_map(|person| person.emails.iter().cloned())
            .collect();
        for person in previous_people {
            let identified_by_mail = person
                .emails
                .iter()
                .any(|email| remaining_mail_emails.contains(email));
            if !identified_by_mail {
                continue;
            }
            if person
                .emails
                .iter()
                .any(|email| present_emails.contains(email))
            {
                continue;
            }
            for email in &person.emails {
                present_emails.insert(email.clone());
            }
            let mail_contexts = self.contexts_from_mail(&person.emails);
            self.contexts_by_person
                .entry(person.id.clone())
                .or_default()
                .extend(mail_contexts);
            self.people.push(person);
        }
        self.people
            .sort_by(|left, right| left.id.0.cmp(&right.id.0));
        self.apply_local_anchors();
        self.recompute_links();
    }

    fn contexts_from_mail(&self, emails: &[String]) -> HashSet<ContextKind> {
        self.messages
            .iter()
            .filter(|message| {
                linkable_addresses(message)
                    .iter()
                    .any(|address| emails.iter().any(|email| email == address))
            })
            .map(|message| message.context)
            .collect()
    }

    fn rebuild_people_from_address_book(&mut self) {
        let (people, contexts) = merge_address_book_entries(self.address_book_entries.clone());
        self.people = people;
        self.contexts_by_person = contexts;
        self.apply_local_anchors();
        self.recompute_links();
    }

    /// A **Person** is visible under All, and under Work or Personal when an
    /// **AddressBookSource** entry in that **Context** merged into them.
    pub fn in_context(&self, person_id: &PersonId, filter: ContextFilter) -> bool {
        match filter {
            ContextFilter::All => true,
            ContextFilter::Work | ContextFilter::Personal => self
                .contexts_by_person
                .get(person_id)
                .is_some_and(|contexts| contexts.iter().any(|context| filter.matches(*context))),
        }
    }

    /// Drop **AddressBookSource** contributions and rebuild **Person**s from what remains.
    pub fn forget_address_book_source(&mut self, source_id: &str) {
        let previous_people = self.people.clone();
        self.address_book_entries
            .retain(|entry| entry.source_id != source_id);
        let (people, contexts) = merge_address_book_entries(self.address_book_entries.clone());
        self.people = people;
        self.contexts_by_person = contexts;
        let remaining_mail_emails: HashSet<String> =
            self.messages.iter().flat_map(linkable_addresses).collect();
        let mut present_emails: HashSet<String> = self
            .people
            .iter()
            .flat_map(|person| person.emails.iter().cloned())
            .collect();
        for person in previous_people {
            let identified_by_mail = person
                .emails
                .iter()
                .any(|email| remaining_mail_emails.contains(email));
            if !identified_by_mail {
                continue;
            }
            if person
                .emails
                .iter()
                .any(|email| present_emails.contains(email))
            {
                continue;
            }
            for email in &person.emails {
                present_emails.insert(email.clone());
            }
            self.people.push(person);
        }
        self.people
            .sort_by(|left, right| left.id.0.cmp(&right.id.0));
        self.apply_local_anchors();
        self.recompute_links();
    }

    pub fn ingest_mail(&mut self, messages: Vec<MailMessage>) {
        for message in messages {
            if let Some(existing) = self.messages.iter_mut().find(|m| m.id == message.id) {
                *existing = message;
            } else {
                self.messages.push(message);
            }
        }
        self.recompute_links();
    }

    /// Drop **MailMessage**s that belong only to this **MailSource**.
    pub fn forget_mail_source(&mut self, source_id: &str) {
        let removed_emails: HashSet<String> = self
            .messages
            .iter()
            .filter(|message| message.source_id == source_id)
            .flat_map(linkable_addresses)
            .collect();
        self.messages
            .retain(|message| message.source_id != source_id);
        let address_book_emails: HashSet<String> = self
            .address_book_entries
            .iter()
            .flat_map(|entry| normalize_list(&entry.emails))
            .collect();
        let remaining_mail_emails: HashSet<String> =
            self.messages.iter().flat_map(linkable_addresses).collect();
        self.people.retain(|person| {
            let identified_by_address_book = person
                .emails
                .iter()
                .any(|email| address_book_emails.contains(email));
            let identified_by_remaining_mail = person
                .emails
                .iter()
                .any(|email| remaining_mail_emails.contains(email));
            if identified_by_address_book || identified_by_remaining_mail {
                return true;
            }
            !person
                .emails
                .iter()
                .any(|email| removed_emails.contains(email))
        });
        self.recompute_links();
    }

    pub fn assign_email(&mut self, person_id: &PersonId, email: &str) {
        let normalized = normalize_email(email);
        if normalized.is_empty() {
            return;
        }
        if let Some(person) = self.people.iter_mut().find(|p| &p.id == person_id)
            && !person.emails.iter().any(|e| e == &normalized)
        {
            person.emails.push(normalized);
        }
        self.recompute_links();
    }

    pub fn ensure_person_for_email(&mut self, display_name: &str, email: &str) -> PersonId {
        let normalized = normalize_email(email);
        if let Some(person) = self
            .people
            .iter()
            .find(|p| p.emails.iter().any(|e| e == &normalized))
        {
            return person.id.clone();
        }
        let id = PersonId(format!("person:{}", normalized));
        self.people.push(Person {
            id: id.clone(),
            display_name: display_name.to_string(),
            emails: vec![normalized],
            phones: Vec::new(),
            image: None,
        });
        self.recompute_links();
        id
    }

    pub fn person(&self, person_id: &PersonId) -> Option<&Person> {
        self.people.iter().find(|p| &p.id == person_id)
    }

    pub fn assign_phone(&mut self, person_id: &PersonId, phone: &str) -> Result<(), String> {
        let normalized = normalize_phone(phone);
        if normalized.is_empty() {
            return Err("Telefonnummer fehlt".into());
        }
        let person = self
            .people
            .iter_mut()
            .find(|p| &p.id == person_id)
            .ok_or_else(|| "Person nicht gefunden".to_string())?;
        if !person.phones.iter().any(|p| p == &normalized) {
            person.phones.push(normalized);
        }
        Ok(())
    }

    pub fn history_for(
        &self,
        person_id: &PersonId,
        filter: ContextFilter,
        now_epoch_secs: i64,
    ) -> Vec<MailMessage> {
        let cutoff = now_epoch_secs.saturating_sub(MAIL_HISTORY_WINDOW_SECS);
        let mut out: Vec<MailMessage> = self
            .messages
            .iter()
            .filter(|m| {
                self.links
                    .get(&m.id)
                    .is_some_and(|people| people.contains(person_id))
                    && filter.matches(m.context)
                    && m.sent_at_epoch_secs >= cutoff
            })
            .cloned()
            .collect();
        out.sort_by_key(|a| std::cmp::Reverse(a.sent_at_epoch_secs));
        out
    }

    pub fn resolve_by_email(&self, email: &str) -> Option<&Person> {
        let normalized = normalize_email(email);
        self.people
            .iter()
            .find(|p| p.emails.iter().any(|e| e == &normalized))
    }

    fn recompute_links(&mut self) {
        self.links.clear();
        for message in &self.messages {
            let addrs = linkable_addresses(message);
            let mut linked = HashSet::new();
            for person in &self.people {
                if person.emails.iter().any(|e| addrs.contains(e)) {
                    linked.insert(person.id.clone());
                }
            }
            if !linked.is_empty() {
                self.links.insert(message.id.clone(), linked);
            }
        }
    }
}

fn linkable_addresses(message: &MailMessage) -> HashSet<String> {
    let mut set = HashSet::new();
    for list in [&message.from, &message.to, &message.cc] {
        for email in list {
            let n = normalize_email(email);
            if !n.is_empty() {
                set.insert(n);
            }
        }
    }
    set
}

fn merge_address_book_entries(
    entries: Vec<AddressBookEntry>,
) -> (Vec<Person>, HashMap<PersonId, HashSet<ContextKind>>) {
    let mut parent: Vec<usize> = (0..entries.len()).collect();
    let mut emails_of: Vec<HashSet<String>> = entries
        .iter()
        .map(|e| normalize_list(&e.emails).into_iter().collect())
        .collect();

    fn find(parent: &mut [usize], i: usize) -> usize {
        let mut root = i;
        while parent[root] != root {
            root = parent[root];
        }
        let mut cur = i;
        while parent[cur] != root {
            let next = parent[cur];
            parent[cur] = root;
            cur = next;
        }
        root
    }

    fn union(parent: &mut [usize], emails_of: &mut [HashSet<String>], a: usize, b: usize) {
        let ra = find(parent, a);
        let rb = find(parent, b);
        if ra == rb {
            return;
        }
        parent[rb] = ra;
        let take = std::mem::take(&mut emails_of[rb]);
        emails_of[ra].extend(take);
    }

    // Union entries that already share an email.
    for i in 0..entries.len() {
        for j in (i + 1)..entries.len() {
            if emails_of[i].iter().any(|e| emails_of[j].contains(e)) {
                union(&mut parent, &mut emails_of, i, j);
            }
        }
    }

    let mut roots: HashMap<usize, Vec<usize>> = HashMap::new();
    for i in 0..entries.len() {
        let root = find(&mut parent, i);
        roots.entry(root).or_default().push(i);
    }

    let mut people = Vec::new();
    let mut contexts_by_person = HashMap::new();
    for (root, members) in roots {
        let mut emails: Vec<String> = emails_of[root].iter().cloned().collect();
        emails.sort();
        let display_name = members
            .iter()
            .map(|&i| entries[i].display_name.as_str())
            .find(|n| !n.is_empty())
            .unwrap_or("")
            .to_string();
        let id_key = emails
            .first()
            .cloned()
            .unwrap_or_else(|| format!("anon:{root}"));
        let mut phones = Vec::new();
        let mut seen_phones = HashSet::new();
        for &i in &members {
            for phone in &entries[i].phones {
                let normalized = normalize_phone(phone);
                if normalized.is_empty() || !seen_phones.insert(normalized.clone()) {
                    continue;
                }
                phones.push(normalized);
            }
        }
        let id = PersonId(format!("person:{id_key}"));
        let mut contexts = HashSet::new();
        for &index in &members {
            contexts.insert(entries[index].context);
        }
        let image = members
            .iter()
            .filter_map(|&i| entries[i].image.as_deref())
            .map(str::trim)
            .find(|s| !s.is_empty())
            .map(str::to_string);
        contexts_by_person.insert(id.clone(), contexts);
        people.push(Person {
            id,
            display_name,
            emails,
            phones,
            image,
        });
    }
    people.sort_by(|a, b| a.id.0.cmp(&b.id.0));
    (people, contexts_by_person)
}
