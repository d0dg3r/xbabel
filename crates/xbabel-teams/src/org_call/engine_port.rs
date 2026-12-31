//! The engine as the **Call** bridge sees it, so live and headless tests share one bridge loop.

use std::future::Future;
use std::pin::Pin;

use calling::running_camera::RunningCamera;

use super::origins::OriginLookup;

/// The thread id of a group chat Teams is making.
pub type GroupChat = Pin<Box<dyn Future<Output = Option<String>> + Send>>;

/// Thin async port over `calling::CallEngine` so live and headless tests share one bridge loop.
pub trait OrgCallEnginePort: Send + Sync + 'static {
    fn start_call(&self, spec: calling::CallSpec, start_camera: bool) -> calling::CallHandle;
    fn accept_ring(
        &self,
        ring_id: u64,
        mode: calling::AcceptMode,
    ) -> Pin<Box<dyn Future<Output = Option<calling::CallHandle>> + Send + '_>>;
    /// Dial with a camera that is already open.
    fn start_call_with_camera(
        &self,
        spec: calling::CallSpec,
        camera: RunningCamera,
    ) -> calling::CallHandle {
        drop(camera);
        self.start_call(spec, true)
    }
    /// Answer with a camera that is already open.
    fn accept_ring_with_camera(
        &self,
        ring_id: u64,
        camera: RunningCamera,
    ) -> Pin<Box<dyn Future<Output = Option<calling::CallHandle>> + Send + '_>> {
        drop(camera);
        self.accept_ring(ring_id, calling::AcceptMode::Video)
    }
    /// A new group chat of these people. `None`: Teams made none.
    fn create_group(&self, _user_ids: Vec<String>) -> GroupChat {
        Box::pin(async { None })
    }
    /// Ask the directory where these people come from.
    fn look_up_origins(&self, _mris: Vec<String>) -> OriginLookup {
        Box::pin(async { Vec::new() })
    }
    /// Who this **Account** is in a roster.
    fn own_mri(&self) -> Option<String> {
        None
    }
    fn decline_ring(&self, ring_id: u64);
    fn stop(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>>;
    fn list_cameras(
        &self,
    ) -> Pin<Box<dyn Future<Output = Vec<calling::CameraDevice>> + Send + '_>> {
        Box::pin(async { Vec::new() })
    }
    fn set_default_camera(&self, _camera: calling::DeviceChoice) {}
    fn set_default_mic(&self, _mic: calling::MicSettings) {}
    fn list_audio_devices(
        &self,
    ) -> Pin<Box<dyn Future<Output = calling::DeviceLists> + Send + '_>> {
        Box::pin(async { calling::DeviceLists::default() })
    }
    fn share_picker(&self) -> calling::SharePicker {
        calling::screen::current_share_picker()
    }
    fn list_share_sources(&self) -> Vec<calling::ShareSource> {
        calling::screen::list_share_sources()
    }
}

impl OrgCallEnginePort for calling::CallEngine {
    fn start_call(&self, spec: calling::CallSpec, start_camera: bool) -> calling::CallHandle {
        if start_camera {
            self.start_video_call(spec)
        } else {
            self.start_call(spec)
        }
    }

    fn accept_ring(
        &self,
        ring_id: u64,
        mode: calling::AcceptMode,
    ) -> Pin<Box<dyn Future<Output = Option<calling::CallHandle>> + Send + '_>> {
        Box::pin(async move { calling::CallEngine::accept_ring(self, ring_id, mode, false).await })
    }

    fn start_call_with_camera(
        &self,
        spec: calling::CallSpec,
        camera: RunningCamera,
    ) -> calling::CallHandle {
        let (handle, mut control) = calling::call_channel();
        control.hand_over_camera(camera);
        self.start_call_on(spec, false, true, control);
        handle
    }

    fn accept_ring_with_camera(
        &self,
        ring_id: u64,
        camera: RunningCamera,
    ) -> Pin<Box<dyn Future<Output = Option<calling::CallHandle>> + Send + '_>> {
        Box::pin(calling::CallEngine::accept_ring_with_camera(
            self, ring_id, camera,
        ))
    }

    fn create_group(&self, mut user_ids: Vec<String>) -> GroupChat {
        user_ids.push(self.user_id().to_owned());
        let members = chatsvc::ThreadMembers::new(&self.session());
        Box::pin(async move { members.create_group(&user_ids, None).await.ok() })
    }

    fn look_up_origins(&self, mris: Vec<String>) -> OriginLookup {
        let profiles = chatsvc::UserProfiles::new(&self.session());
        Box::pin(super::origins::look_up_origins(profiles, mris))
    }

    fn own_mri(&self) -> Option<String> {
        Some(super::org_callee_mri(self.user_id()))
    }

    fn decline_ring(&self, ring_id: u64) {
        calling::CallEngine::decline_ring(self, ring_id);
    }

    fn stop(&self) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        Box::pin(async move {
            calling::CallEngine::stop(self).await;
        })
    }

    fn list_cameras(
        &self,
    ) -> Pin<Box<dyn Future<Output = Vec<calling::CameraDevice>> + Send + '_>> {
        Box::pin(async move {
            tokio::task::spawn_blocking(calling::camera::list_cameras)
                .await
                .unwrap_or_default()
        })
    }

    fn set_default_camera(&self, camera: calling::DeviceChoice) {
        calling::CallEngine::set_default_camera(self, camera);
    }

    fn set_default_mic(&self, mic: calling::MicSettings) {
        calling::CallEngine::set_default_mic(self, mic);
    }

    fn list_audio_devices(
        &self,
    ) -> Pin<Box<dyn Future<Output = calling::DeviceLists> + Send + '_>> {
        Box::pin(async move {
            tokio::task::spawn_blocking(|| {
                let factory = calling::devices::shared_factory();
                calling::devices::list_devices(&factory)
            })
            .await
            .unwrap_or_default()
        })
    }
}
