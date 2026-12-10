//! Background inline chat media application for the GPUI shell.

use std::sync::Arc;

use gpui_kit::{Image, ImageFormat};

use crate::{ChatMediaItem, XbabelHubView};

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

/// The image format of downloaded chat media, read from its first bytes.
fn detect_image_format(bytes: &[u8]) -> Option<ImageFormat> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(ImageFormat::Png)
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some(ImageFormat::Jpeg)
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some(ImageFormat::Gif)
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some(ImageFormat::Webp)
    } else if bytes.starts_with(b"BM") {
        Some(ImageFormat::Bmp)
    } else {
        None
    }
}
