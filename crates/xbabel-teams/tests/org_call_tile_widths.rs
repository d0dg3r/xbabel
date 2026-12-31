//! The drawn width of each **Participant** reaches the engine (teams-engine-upstream-wave-3 ticket 19).

use xbabel_core::ParticipantTile;
use xbabel_teams::org_call::tile_wants;
use xbabel_teams::teams_engine::calling::TileDetail;

fn tile(id: &str, width: u32) -> ParticipantTile {
    ParticipantTile {
        participant_id: id.into(),
        width,
    }
}

#[test]
fn a_small_tile_asks_for_a_small_picture_and_a_large_one_for_a_sharp_one() {
    let wants = tile_wants(&[tile("ada", 176), tile("bea", 1200)], &[]);
    let asked: Vec<_> = wants
        .iter()
        .map(|want| (want.mri.as_str(), want.detail, want.width))
        .collect();
    assert_eq!(
        asked,
        [
            ("ada", TileDetail::Small, 176),
            ("bea", TileDetail::Medium, 1200)
        ]
    );
}

#[test]
fn a_tile_a_little_narrower_than_the_step_keeps_its_size() {
    let before = tile_wants(&[tile("ada", 900)], &[]);
    assert_eq!(before[0].detail, TileDetail::Medium);
    let after = tile_wants(&[tile("ada", 840)], &before);
    assert_eq!(after[0].detail, TileDetail::Medium);
    assert_eq!(
        tile_wants(&[tile("ada", 840)], &[])[0].detail,
        TileDetail::Small
    );
}
