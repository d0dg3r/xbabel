//! A **Call** starts on the saved **HubCallDevices**.

use super::*;

impl HubController {
    /// Applies the saved **HubCallDevices** once for this **Call**.
    /// A saved device absent from the refreshed list is the system default for that role only.
    /// A failed refresh leaves the Call unapplied so a later Connected event can try again.
    /// A SIP **Call** reads the saved speaker and microphone and does not open the camera.
    pub(crate) fn apply_saved_hub_call_devices_once(&mut self, account_id: &AccountId) {
        if self.call.hub_call_devices_applied {
            return;
        }
        if self.account_is_sip(account_id) {
            self.call.hub_call_devices_applied = true;
            let saved = self.hub_call_devices();
            let catalog_loaded = self.hub_listed_devices_refreshed;
            self.selected_audio_input = Self::sip_device_or_system(
                saved.microphone,
                &self.hub_listed_inputs,
                catalog_loaded,
            );
            self.selected_audio_output =
                Self::sip_device_or_system(saved.speaker, &self.hub_listed_outputs, catalog_loaded);
            return;
        }
        // Held for the attempt so a Connected event drained mid-refresh cannot start a second apply.
        // Cleared again when refresh or select fails, so a later Connected event can retry.
        self.call.hub_call_devices_applied = true;
        if !self.apply_saved_hub_call_devices(account_id) {
            self.call.hub_call_devices_applied = false;
        }
    }

    fn apply_saved_hub_call_devices(&mut self, account_id: &AccountId) -> bool {
        let (input_keys, output_keys, camera_keys): (Vec<String>, Vec<String>, Vec<String>) =
            if self.computer_call_devices.is_some() {
                (
                    self.hub_listed_inputs
                        .iter()
                        .map(|device| device.key.clone())
                        .collect(),
                    self.hub_listed_outputs
                        .iter()
                        .map(|device| device.key.clone())
                        .collect(),
                    self.hub_listed_cameras
                        .iter()
                        .map(|device| device.key.clone())
                        .collect(),
                )
            } else {
                let Ok(lists) = self.refresh_call_audio_devices(account_id) else {
                    return false;
                };
                let Ok(cameras) = self.refresh_call_cameras(account_id) else {
                    return false;
                };
                (
                    lists
                        .inputs
                        .iter()
                        .map(|device| device.key.clone())
                        .collect(),
                    lists
                        .outputs
                        .iter()
                        .map(|device| device.key.clone())
                        .collect(),
                    cameras.iter().map(|device| device.key.clone()).collect(),
                )
            };
        let saved = self.hub_call_devices();
        let mic = xbabel_core::MicSettings {
            noise_suppression: self.hub_noise_suppression(),
            music_mode: self.hub_music_mode(),
        };
        let mirror = self.hub_mirror_self_view();
        let camera = Self::listed_device_or_default(saved.camera.clone(), &camera_keys);
        let camera = match &self.computer_call_devices {
            Some(computer) => computer.call_camera(camera),
            None => camera,
        };
        let applied = self
            .select_call_audio_input(
                account_id,
                Self::listed_device_or_default(saved.microphone.clone(), &input_keys),
            )
            .is_ok()
            && self
                .send_call_audio_output(
                    account_id,
                    Self::listed_device_or_default(saved.speaker.clone(), &output_keys),
                )
                .is_ok()
            && self.select_call_camera(account_id, camera).is_ok()
            && self.set_call_mic_settings(account_id, mic).is_ok();
        if applied {
            self.call_self_view_mirrored = mirror;
        }
        applied
    }

    /// A saved device missing from a loaded catalog is the system device.
    /// An empty loaded catalog has no known choice, so the saved key is the system device.
    /// A choice that is in the catalog stays that choice. A catalog that was not loaded leaves the saved key.
    fn sip_device_or_system(
        saved: xbabel_core::DeviceChoice,
        known: &[xbabel_core::AudioDevice],
        catalog_loaded: bool,
    ) -> xbabel_core::DeviceChoice {
        match saved {
            xbabel_core::DeviceChoice::Device(key)
                if catalog_loaded && !known.iter().any(|device| device.key == key) =>
            {
                xbabel_core::DeviceChoice::SystemDefault
            }
            other => other,
        }
    }

    fn listed_device_or_default(
        saved: xbabel_core::DeviceChoice,
        keys: &[String],
    ) -> xbabel_core::DeviceChoice {
        match saved {
            xbabel_core::DeviceChoice::Device(key) if keys.iter().any(|found| found == &key) => {
                xbabel_core::DeviceChoice::Device(key)
            }
            xbabel_core::DeviceChoice::Device(_) => xbabel_core::DeviceChoice::SystemDefault,
            system => system,
        }
    }
}
