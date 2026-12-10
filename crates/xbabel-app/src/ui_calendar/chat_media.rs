//! Background inline chat media application for the GPUI shell, and the bounded stream image.

use std::sync::Arc;

use gpui_kit::{Image, ImageFormat};

use super::*;

/// A fetched stream image with its pixel size, when the header could be read.
#[derive(Clone)]
pub(crate) enum ChatMediaItem {
    Ready(Arc<Image>, Option<(u32, u32)>),
    Failed,
}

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

/// Pixel size from the image header, without decoding the picture.
fn image_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?
        .into_dimensions()
        .ok()
}

/// The whole image at its own aspect ratio inside the stream bounds (`surface::stream_image_size`).
pub(super) fn stream_image(image: &Arc<Image>, size: Option<(u32, u32)>) -> AnyElement {
    let (width, height) = size
        .map(|(w, h)| surface::stream_image_size(w, h))
        .unwrap_or((
            surface::STREAM_IMAGE_MAX_WIDTH_PX,
            surface::STREAM_IMAGE_MAX_HEIGHT_PX,
        ));
    div()
        .pt(px(2.))
        .child(
            img(ImageSource::Image(image.clone()))
                .w(px(width))
                .h(px(height))
                .object_fit(ObjectFit::Contain)
                .rounded(px(8.)),
        )
        .into_any_element()
}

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
                        let size = image_dimensions(&bytes);
                        ChatMediaItem::Ready(Arc::new(Image::from_bytes(format, bytes)), size)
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
