//! How large the picture of each **Participant** must be, as the engine asks for it.

use calling::{TileDetail, VideoWant};
use xbabel_core::ParticipantTile;

/// The wants for `tiles`. `previous` are the wants sent last: a tile keeps its size around a
/// step, so resizing the window does not ask again each time.
pub fn tile_wants(tiles: &[ParticipantTile], previous: &[VideoWant]) -> Vec<VideoWant> {
    let held = |mri: &str| previous.iter().find(|want| want.mri == mri);
    tiles
        .iter()
        .map(|tile| VideoWant {
            mri: tile.participant_id.clone(),
            detail: TileDetail::for_width(
                tile.width as f32,
                held(&tile.participant_id).map(|want| want.detail),
            ),
            width: tile.width,
        })
        .collect()
}
