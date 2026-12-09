//! The `calling` engine's microphone and remote taps at the **Hub** seam (ADR-0036).

use calling::transcript_tap::{TAP_CAP_SAMPLES, TranscriptTap, microphone_tap, remote_tap};
use xbabel_core::CallAudioTap;

/// The microphone after the mic chain of whichever native **Call** runs, 16 kHz mono in memory.
pub struct EngineMicrophoneTap(TranscriptTap);

impl Default for EngineMicrophoneTap {
    fn default() -> Self {
        EngineMicrophoneTap(microphone_tap().clone())
    }
}

impl CallAudioTap for EngineMicrophoneTap {
    fn start(&mut self) {
        self.0.take();
        self.0.start();
    }

    fn stop(&mut self) {
        self.0.stop();
    }

    fn take(&mut self) -> Vec<i16> {
        self.0.take()
    }

    fn position_ms(&self) -> u64 {
        self.0.len() as u64 / 16
    }

    fn reached_cap(&self) -> bool {
        self.0.len() >= TAP_CAP_SAMPLES
    }
}

/// The remote side of whichever native **Call** runs, on the microphone's clock (ADR-0036).
pub struct EngineRemoteTap(TranscriptTap);

impl Default for EngineRemoteTap {
    fn default() -> Self {
        EngineRemoteTap(remote_tap().clone())
    }
}

impl CallAudioTap for EngineRemoteTap {
    /// Starts after the microphone; the gap until now is silence, so both sides share one clock.
    fn start(&mut self) {
        self.0.start();
    }

    fn stop(&mut self) {
        self.0.stop();
    }

    fn take(&mut self) -> Vec<i16> {
        self.0.take()
    }

    fn position_ms(&self) -> u64 {
        self.0.len() as u64 / 16
    }

    fn reached_cap(&self) -> bool {
        self.0.len() >= TAP_CAP_SAMPLES
    }
}
