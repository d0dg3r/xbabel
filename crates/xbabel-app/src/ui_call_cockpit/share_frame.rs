//! The shared screen on the **Call** stage: the frame fits the stage, keeps its aspect ratio,
//! and starts at the stage's top edge, so free space falls below it and not above.

use super::*;
use std::sync::Arc;

/// Where the shared screen frame is drawn: as large as fits in `stage` with its aspect ratio
/// kept, centered across, and anchored to the stage's top edge.
pub(super) fn shared_screen_image_bounds(
    stage: Bounds<Pixels>,
    frame: Size<DevicePixels>,
) -> Bounds<Pixels> {
    let frame_width = frame.width.0 as f32;
    let frame_height = frame.height.0 as f32;
    let scale = (f32::from(stage.size.width) / frame_width)
        .min(f32::from(stage.size.height) / frame_height);
    let shown = size(px(frame_width * scale), px(frame_height * scale));
    Bounds::new(
        point(
            stage.origin.x + (stage.size.width - shown.width) / 2.0,
            stage.origin.y,
        ),
        shown,
    )
}

/// Draws the shared screen frame into the space the stage gives it, top-anchored.
/// `img` with `ObjectFit::Contain` would center it vertically instead.
pub(super) fn shared_screen_picture(image: Arc<RenderImage>) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            if image.frame_count() == 0 {
                return;
            }
            let shown = shared_screen_image_bounds(bounds, image.size(0));
            let _ = window.paint_image(bounds, shown, Corners::default(), image, 0, false);
        },
    )
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::shared_screen_image_bounds;
    use gpui_kit::{Bounds, DevicePixels, point, px, size};

    #[test]
    fn a_shared_screen_wider_than_the_stage_starts_at_the_stage_top_edge() {
        let stage = Bounds::new(point(px(10.), px(50.)), size(px(1600.), px(1000.)));

        let shown = shared_screen_image_bounds(stage, size(DevicePixels(1920), DevicePixels(1080)));

        assert_eq!(
            shown,
            Bounds::new(point(px(10.), px(50.)), size(px(1600.), px(900.)))
        );
    }

    #[test]
    fn a_shared_screen_taller_than_the_stage_is_centered_across_at_the_top_edge() {
        let stage = Bounds::new(point(px(0.), px(40.)), size(px(1600.), px(450.)));

        let shown = shared_screen_image_bounds(stage, size(DevicePixels(1280), DevicePixels(720)));

        assert_eq!(
            shown,
            Bounds::new(point(px(400.), px(40.)), size(px(800.), px(450.)))
        );
    }
}
