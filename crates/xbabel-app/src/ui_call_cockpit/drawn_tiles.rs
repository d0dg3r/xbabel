//! How wide the picture of each **Participant** is painted, measured while painting and handed to
//! the **Hub** after it.

use super::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// The shape of a camera picture.
const PICTURE_RATIO: f32 = 16. / 9.;

/// The tiles of the last frame, in device pixels.
#[derive(Default, Clone)]
pub(crate) struct DrawnTiles(Rc<RefCell<HashMap<String, u32>>>);

/// The width of a picture that covers a tile of this size: wider than an upright tile.
fn picture_width(tile: Size<Pixels>, scale: f32) -> u32 {
    let covering = f32::from(tile.width).max(f32::from(tile.height) * PICTURE_RATIO);
    (covering * scale).max(0.).ceil() as u32
}

impl DrawnTiles {
    pub(super) fn start_frame(&self) {
        self.0.borrow_mut().clear();
    }

    /// Fills a tile and notes how large it is.
    pub(super) fn measure(&self, participant_id: &str) -> impl IntoElement + use<> {
        let (tiles, id) = (Rc::clone(&self.0), participant_id.to_owned());
        canvas(
            move |bounds, window, _| {
                let width = picture_width(bounds.size, window.scale_factor());
                tiles.borrow_mut().insert(id, width);
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}

impl XbabelHubView {
    pub(crate) fn sync_call_pictures(&mut self, cx: &mut Context<Self>) {
        let mut drop_hook = call_pictures::GpuiAppImageDrop(cx);
        self.hub.flush_call_pictures(
            &mut self.call_pictures,
            std::time::Instant::now(),
            &mut drop_hook,
        );
    }

    /// Off the **Call Cockpit** no tile is painted, and small pictures are enough.
    pub(crate) fn report_drawn_call_tiles(&mut self) {
        if self.hub.section() != HubSection::Calls || !self.hub.hub_window_visible() {
            self.cockpit_ui.drawn_tiles.start_frame();
        }
        let drawn = self.cockpit_ui.drawn_tiles.0.borrow();
        self.hub.report_drawn_call_tiles(&drawn);
    }
}

#[cfg(test)]
mod tests {
    use super::{DrawnTiles, picture_width};
    use gpui::{Context, IntoElement, ParentElement, Render, Styled, TestAppContext, Window, div};
    use gpui_kit::{px, size};

    /// A padded tile 320x180, painted for Ada.
    struct OneTile(DrawnTiles);

    impl Render for OneTile {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            self.0.start_frame();
            let tile = div().relative().w(px(320.)).h(px(180.)).p(px(20.));
            div().size_full().child(tile.child(self.0.measure("ada")))
        }
    }

    #[test]
    fn a_painted_tile_notes_its_whole_size() {
        let mut app = TestAppContext::single();
        let tiles = DrawnTiles::default();
        let (_, window) = app.add_window_view(|_, _| OneTile(tiles.clone()));
        window.run_until_parked();
        let scale = window.update(|window, _| window.scale_factor());
        assert_eq!(tiles.0.borrow()["ada"], (320. * scale) as u32);
    }

    #[test]
    fn a_picture_covers_its_tile_in_device_pixels() {
        assert_eq!(picture_width(size(px(640.), px(360.)), 1.), 640);
        assert_eq!(picture_width(size(px(640.), px(360.)), 1.5), 960);
        assert_eq!(picture_width(size(px(400.), px(900.)), 1.), 1600);
    }
}
