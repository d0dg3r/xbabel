//! How a remote tile shows the markers the **Hub** returned: the dominant speaker's outline,
//! mic off, and a reaction the **Participant** just sent.

use super::*;

/// How a remote tile shows the markers the **Hub** returned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct RemoteTileFrame {
    /// The dominant speaker's tile is outlined.
    pub(super) speaker_outline: bool,
    pub(super) mic_off: bool,
    /// The glyph of the reaction the **Participant** just sent.
    pub(super) reaction: Option<&'static str>,
}

pub(super) fn remote_tile_frame(tile: &controller::CallRemoteTile) -> RemoteTileFrame {
    RemoteTileFrame {
        speaker_outline: tile.dominant_speaker,
        mic_off: tile.muted == Some(true),
        reaction: tile.reaction.map(reaction_glyph),
    }
}

/// The emoji jitsi-meet shows for each reaction; the raised hand as a hand.
fn reaction_glyph(reaction: xbabel_core::CallReaction) -> &'static str {
    use xbabel_core::CallReaction as R;
    match reaction {
        R::Like => "👍",
        R::Love => "❤️",
        R::Clap => "👏",
        R::Laugh => "😂",
        R::Surprised => "😮",
        R::Boo => "😡",
        R::Silence => "🤫",
        R::RaisedHand => "✋",
    }
}

/// The reaction badge in a tile's top-right corner.
pub(super) fn reaction_badge(glyph: &'static str, bg: Rgba, border: Rgba) -> Div {
    div()
        .absolute()
        .top_1()
        .right_1()
        .px_1p5()
        .py_0p5()
        .rounded_full()
        .bg(bg)
        .border_1()
        .border_color(border)
        .child(glyph)
}

/// «Extern», «Gast» or «Nicht verifiziert» behind a name. The border keeps it apart from the
/// name: anybody can type «(Extern)» into theirs.
pub(super) fn origin_badge(mark: &'static str, color: Rgba) -> Div {
    div()
        .flex_none()
        .px_1()
        .rounded_sm()
        .border_1()
        .border_color(color)
        .text_size(px(10.))
        .text_color(color)
        .child(mark)
}

pub(super) fn mic_off_icon(color: Rgba) -> Svg {
    svg()
        .path(surface::LucideIcon::MicOff.asset_path())
        .size(px(12.))
        .flex_none()
        .text_color(color)
}

#[cfg(test)]
mod tests {
    use super::{RemoteTileFrame, remote_tile_frame};
    use crate::controller;
    use xbabel_core::VideoKey;

    fn tile(muted: Option<bool>, dominant_speaker: bool) -> controller::CallRemoteTile {
        controller::CallRemoteTile {
            participant_id: "b7c41d02".into(),
            display_name: "Browser".into(),
            origin_mark: None,
            image: None,
            video_key: VideoKey::Participant("b7c41d02".into()),
            has_video: true,
            muted,
            dominant_speaker,
            reaction: None,
        }
    }

    #[test]
    fn the_dominant_speaker_tile_is_outlined_and_a_muted_tile_shows_mic_off() {
        assert_eq!(
            remote_tile_frame(&tile(Some(true), true)),
            RemoteTileFrame {
                speaker_outline: true,
                mic_off: true,
                reaction: None,
            }
        );
        assert_eq!(
            remote_tile_frame(&tile(None, false)),
            RemoteTileFrame {
                speaker_outline: false,
                mic_off: false,
                reaction: None,
            }
        );
    }

    #[test]
    fn a_tile_whose_participant_just_reacted_shows_that_reaction() {
        let mut reacted = tile(None, false);
        reacted.reaction = Some(xbabel_core::CallReaction::Clap);

        assert_eq!(
            (
                remote_tile_frame(&reacted).reaction,
                remote_tile_frame(&tile(None, false)).reaction
            ),
            (Some("👏"), None)
        );
    }
}
