//! The pictures the stream holds, within a byte budget.

use std::collections::{HashMap, HashSet, VecDeque};

use super::check::StreamPicture;
use crate::call_pictures::ImageDropHook;

/// Room for about 90 pictures at display scale 1 and about 23 at display scale 2.
const BUDGET_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Clone)]
pub(crate) enum ChatMediaItem {
    Ready(StreamPicture),
    /// The download failed, or the picture was refused.
    Failed,
}

struct Held {
    item: ChatMediaItem,
    last_used: u64,
}

impl Held {
    fn bytes(&self) -> u64 {
        match &self.item {
            ChatMediaItem::Ready(picture) => {
                picture.image.as_bytes(0).map_or(0, <[u8]>::len) as u64
            }
            ChatMediaItem::Failed => 0,
        }
    }

    fn give_back(self, drop_hook: &mut impl ImageDropHook) {
        if let ChatMediaItem::Ready(picture) = self.item {
            drop_hook.drop_image(picture.image);
        }
    }
}

pub(crate) struct StreamPictures {
    held: HashMap<String, Held>,
    budget: u64,
    /// Counts the passes of `release_unused`; the clock of `Held::last_used`.
    pass: u64,
    display_scale: f32,
    /// Fetched, not yet prepared.
    waiting: VecDeque<(String, Vec<u8>)>,
    preparing: bool,
}

impl Default for StreamPictures {
    fn default() -> Self {
        Self::with_budget(BUDGET_BYTES)
    }
}

impl StreamPictures {
    pub(crate) fn with_budget(budget: u64) -> Self {
        Self {
            held: HashMap::new(),
            budget,
            pass: 0,
            display_scale: 1.0,
            waiting: VecDeque::new(),
            preparing: false,
        }
    }

    pub(crate) fn get(&self, url: &str) -> Option<&ChatMediaItem> {
        self.held.get(url).map(|held| &held.item)
    }

    pub(super) fn insert(
        &mut self,
        url: String,
        item: ChatMediaItem,
        drop_hook: &mut impl ImageDropHook,
    ) {
        if matches!(item, ChatMediaItem::Failed)
            && matches!(self.get(&url), Some(ChatMediaItem::Ready(_)))
        {
            return;
        }
        let last_used = self.pass;
        if let Some(previous) = self.held.insert(url, Held { item, last_used }) {
            previous.give_back(drop_hook);
        }
    }

    /// Queues a fetched picture for `next_waiting`.
    pub(super) fn wait(&mut self, url: String, bytes: Vec<u8>) {
        self.waiting.push_back((url, bytes));
    }

    /// Whether the caller is to start preparing: something waits and nobody prepares yet.
    pub(super) fn start_preparing(&mut self) -> bool {
        let start = !self.preparing && !self.waiting.is_empty();
        self.preparing |= start;
        start
    }

    /// The next picture to prepare with the current display scale. `None` ends the preparing.
    pub(super) fn next_waiting(&mut self) -> Option<(String, Vec<u8>, f32)> {
        let next = self.waiting.pop_front();
        self.preparing = next.is_some();
        next.map(|(url, bytes)| (url, bytes, self.display_scale))
    }

    /// Notes the pictures of the open **Conversation** as used, then releases others, longest
    /// unused first, until the budget holds. Returns the released addresses.
    pub(super) fn release_unused(
        &mut self,
        open: &HashSet<&str>,
        drop_hook: &mut impl ImageDropHook,
    ) -> Vec<String> {
        self.pass += 1;
        for url in open {
            if let Some(held) = self.held.get_mut(*url) {
                held.last_used = self.pass;
            }
        }
        let mut total: u64 = self.held.values().map(Held::bytes).sum();
        if total <= self.budget {
            return Vec::new();
        }
        let mut unused: Vec<_> = self
            .held
            .iter()
            .filter(|(url, held)| held.bytes() > 0 && !open.contains(url.as_str()))
            .map(|(url, held)| (held.last_used, url.clone()))
            .collect();
        unused.sort();
        let mut released = Vec::new();
        for (_, url) in unused {
            if total <= self.budget {
                break;
            }
            if let Some(held) = self.held.remove(&url) {
                total -= held.bytes();
                held.give_back(drop_hook);
                released.push(url);
            }
        }
        released
    }

    /// Notes the display scale. Returns, once each, the addresses of the pictures that were scaled
    /// down for a smaller one; they stay until their new version is inserted.
    pub(super) fn set_display_scale(&mut self, scale: f32) -> Vec<String> {
        self.display_scale = scale;
        let mut outgrown = Vec::new();
        for (url, held) in &mut self.held {
            if let ChatMediaItem::Ready(picture) = &mut held.item
                && picture.scaled_for.is_some_and(|before| before < scale)
            {
                picture.scaled_for = Some(scale);
                outgrown.push(url.clone());
            }
        }
        outgrown
    }
}
