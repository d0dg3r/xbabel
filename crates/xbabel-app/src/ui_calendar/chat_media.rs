//! Background inline chat media application for the GPUI shell.

use std::sync::Arc;

use gpui_kit::Image;

use crate::{ChatMediaItem, XbabelHubView, detect_image_format};

impl XbabelHubView {
    pub(crate) fn apply_background_chat_media(&mut self) -> bool {
        let fetched = self.hub.take_loaded_chat_media();
        if fetched.is_empty() {
            return false;
        }
        let mut changed = false;
        for (url, result) in fetched {
            let item = match result {
                Ok(bytes) => match detect_image_format(&bytes) {
                    Some(format) => {
                        ChatMediaItem::Ready(Arc::new(Image::from_bytes(format, bytes)))
                    }
                    None => ChatMediaItem::Failed,
                },
                Err(_) => ChatMediaItem::Failed,
            };
            self.chat_media.insert(url, item);
            changed = true;
        }
        changed
    }
}
