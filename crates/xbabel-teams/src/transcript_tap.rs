//! The `calling` engine's microphone tap at the **Hub** seam (ADR-0036).

use calling::transcript_tap::{TranscriptTap, microphone_tap};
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
}
