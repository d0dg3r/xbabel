//! Pictures of the stream: fetched bytes are checked and scaled off the UI side, then held in a
//! cache with a fixed byte budget.

mod cache;
mod check;
#[cfg(test)]
mod tests;

use super::*;
use crate::call_pictures::GpuiAppImageDrop;
pub(crate) use cache::{ChatMediaItem, StreamPictures};
use check::StreamPicture;

/// The whole picture at its own aspect ratio inside the stream bounds (`surface::stream_image_size`).
pub(super) fn stream_image(picture: &StreamPicture) -> AnyElement {
    let (width, height) = surface::stream_image_size(picture.size.0, picture.size.1);
    div()
        .pt(px(2.))
        .debug_selector(|| "stream-picture".into())
        .child(
            img(ImageSource::Render(picture.image.clone()))
                .w(px(width))
                .h(px(height))
                .object_fit(ObjectFit::Contain)
                .rounded(px(8.)),
        )
        .into_any_element()
}

/// Runs off the UI side. A decoder that panics on a crafted picture refuses it.
fn prepared(bytes: &[u8], display_scale: f32) -> ChatMediaItem {
    match std::panic::catch_unwind(|| check::prepare(bytes, display_scale)) {
        Ok(Ok(picture)) => ChatMediaItem::Ready(picture),
        Ok(Err(_)) | Err(_) => ChatMediaItem::Failed,
    }
}

impl XbabelHubView {
    /// Takes fetched pictures, prepares them off the UI side, and releases the ones over budget.
    pub(crate) fn poll_chat_media(&mut self, cx: &mut Context<Self>) {
        if let Some(scale) = largest_display_scale(cx) {
            let outgrown = self.chat_media.set_display_scale(scale);
            self.hub.forget_chat_media(&outgrown);
        }
        for (url, fetched) in self.hub.take_loaded_chat_media() {
            match fetched {
                Ok(bytes) => self.chat_media.wait(url, bytes),
                Err(_) => self.show_chat_media(url, ChatMediaItem::Failed, cx),
            }
        }
        self.release_unused_chat_media(cx);
        if self.chat_media.start_preparing() {
            // One after the other: a single picture may need `MAX_DECODED_BYTES` while it decodes.
            cx.spawn(async move |this, cx| {
                while let Ok(Some((url, bytes, scale))) =
                    this.update(cx, |view, _| view.chat_media.next_waiting())
                {
                    let item = cx
                        .background_executor()
                        .spawn(async move { prepared(&bytes, scale) })
                        .await;
                    let shown = this.update(cx, |view, cx| {
                        view.show_chat_media(url, item, cx);
                        view.release_unused_chat_media(cx);
                    });
                    if shown.is_err() {
                        break;
                    }
                }
            })
            .detach();
        }
    }

    fn show_chat_media(&mut self, url: String, item: ChatMediaItem, cx: &mut Context<Self>) {
        let mut drop_hook = GpuiAppImageDrop(cx);
        self.chat_media.insert(url, item, &mut drop_hook);
        cx.notify();
    }

    fn release_unused_chat_media(&mut self, cx: &mut Context<Self>) {
        let open = self.hub.open_thread_picture_urls().collect();
        let mut drop_hook = GpuiAppImageDrop(cx);
        let released = self.chat_media.release_unused(&open, &mut drop_hook);
        self.hub.forget_chat_media(&released);
    }
}

/// The Hub may stand on any display; the largest scale among its windows is sharp on each.
fn largest_display_scale(cx: &mut App) -> Option<f32> {
    let windows = cx.windows();
    windows
        .into_iter()
        .filter_map(|window| window.update(cx, |_, window, _| window.scale_factor()).ok())
        .reduce(f32::max)
}
