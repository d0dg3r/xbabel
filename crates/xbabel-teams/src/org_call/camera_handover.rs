//! The camera of a **DeviceCheck** on its way into a **Call**: it stays open, so the picture is
//! there at once and the camera light does not go out in between.

use std::sync::{Arc, LazyLock, Mutex};

use calling::camera::CameraSelection;
use calling::running_camera::RunningCamera;
use xbabel_core::{CallStartMedia, DeviceChoice};

use super::{OrgCallEnginePort, to_calling_device_choice};

/// A camera the **DeviceCheck** holds open. Dropping it switches the camera off.
pub struct CheckCamera {
    choice: calling::DeviceChoice,
    camera: RunningCamera,
}

impl CheckCamera {
    /// Opens the camera the way a **Call** does. `choice` is a camera the engine lists.
    pub fn open(choice: &DeviceChoice) -> Option<Self> {
        let choice = to_calling_device_choice(choice);
        let camera = RunningCamera::open(
            CameraSelection::Saved(choice.clone()),
            calling::VideoQuality::default(),
            Arc::default(),
            |_| {},
            |_| {},
            |_| {},
        )
        .ok()?;
        Some(Self { choice, camera })
    }
}

/// The place between the **DeviceCheck** and the bridge of the **Call**. It holds one camera.
#[derive(Clone, Default)]
pub struct CameraHandover(Arc<Mutex<Option<CheckCamera>>>);

impl CameraHandover {
    /// The one every live bridge of this process looks at.
    pub fn of_this_computer() -> Self {
        static HANDOVER: LazyLock<CameraHandover> = LazyLock::new(CameraHandover::default);
        HANDOVER.clone()
    }

    pub fn offer(&self, mut camera: CheckCamera) {
        camera.camera.detach();
        *self.0.lock().expect("camera handover") = Some(camera);
    }

    /// Switches a camera off that no **Call** took.
    pub fn withdraw(&self) {
        self.0.lock().expect("camera handover").take();
    }

    /// The waiting camera for a **Call** with video. A **Call** without video switches it off.
    pub(super) fn take_for(
        &self,
        media: CallStartMedia,
        engine: &impl OrgCallEnginePort,
    ) -> Option<RunningCamera> {
        let waiting = self.0.lock().expect("camera handover").take()?;
        if media != CallStartMedia::Video {
            return None;
        }
        // The **Call** names the camera it runs with, so the same choice later opens nothing.
        engine.set_default_camera(waiting.choice);
        Some(waiting.camera)
    }
}

#[cfg(test)]
#[path = "camera_handover_tests.rs"]
mod tests;
