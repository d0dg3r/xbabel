//! Audio samples of a Teams Org **Call** reach the **Hub** (teams-org-call-surfaces 04).

use xbabel_core::{CallAudioSample, CallEvent};
use xbabel_teams::org_call::map_call_update;
use xbabel_teams::teams_engine::calling::{CallUpdate, StatsSample};

#[test]
fn engine_audio_sample_becomes_a_hub_call_event() {
    let mut sample = StatsSample::default();
    sample.audio.in_codec = "opus".into();
    sample.audio.in_bytes = 8_000;
    sample.audio.in_lost = 3;
    sample.audio.in_concealed_samples = 12;
    sample.audio.collected_ms = Some(2_000);

    assert_eq!(
        map_call_update(CallUpdate::Sample(sample)),
        vec![CallEvent::AudioSample(CallAudioSample {
            codec: "opus".into(),
            bytes: 8_000,
            loss: 3,
            concealed_samples: 12,
            collected_ms: 2_000,
        })]
    );
}
