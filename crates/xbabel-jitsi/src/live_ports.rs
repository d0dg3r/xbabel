//! The real ports: `config.js` over HTTPS and the XMPP WebSocket on `tokio-tungstenite`.
//! Nothing from the session is written to disk.

use std::sync::Arc;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;

use crate::ports::{
    BoxFuture, CallAudioDevices, ConfigSource, FrameLink, JitsiPorts, XmppTransport,
};
use xbabel_core::{AudioDevice, DeviceChoice, DeviceLists, MicSettings, NoiseSuppression};

const CONFIG_TIMEOUT: Duration = Duration::from_secs(10);

impl JitsiPorts {
    /// `config.js` over HTTP(S) and the XMPP WebSocket of the deployment.
    pub fn live() -> JitsiPorts {
        JitsiPorts {
            config: Arc::new(HttpConfigSource),
            transport: Arc::new(WebSocketTransport),
            devices: Arc::new(PlatformAudioDevices),
        }
    }
}

/// `GET <origin>/config.js`.
pub struct HttpConfigSource;

impl ConfigSource for HttpConfigSource {
    fn config_js(&self, origin: String) -> BoxFuture<'_, Option<String>> {
        Box::pin(async move {
            tokio::task::spawn_blocking(move || {
                let client = reqwest::blocking::Client::builder()
                    .timeout(CONFIG_TIMEOUT)
                    .build()
                    .ok()?;
                let resp = client.get(format!("{origin}/config.js")).send().ok()?;
                if !resp.status().is_success() {
                    return None;
                }
                resp.text().ok()
            })
            .await
            .ok()
            .flatten()
        })
    }
}

/// RFC 7395 XMPP over WebSocket, subprotocol `xmpp`.
pub struct WebSocketTransport;

impl XmppTransport for WebSocketTransport {
    fn open(&self, ws_url: String) -> BoxFuture<'_, Result<FrameLink, String>> {
        Box::pin(async move {
            let mut req = ws_url
                .as_str()
                .into_client_request()
                .map_err(|e| e.to_string())?;
            req.headers_mut().insert(
                "Sec-WebSocket-Protocol",
                "xmpp".parse().map_err(|_| "Header".to_string())?,
            );
            let (ws, _) = tokio_tungstenite::connect_async(req)
                .await
                .map_err(|e| format!("XMPP-WebSocket: {e}"))?;
            let (mut sink, mut stream) = ws.split();
            let (outgoing, mut out_rx) = mpsc::unbounded_channel::<String>();
            let (in_tx, incoming) = mpsc::unbounded_channel::<String>();
            tokio::spawn(async move {
                while let Some(frame) = out_rx.recv().await {
                    if sink.send(Message::text(frame)).await.is_err() {
                        return;
                    }
                }
                let _ = sink.close().await;
            });
            tokio::spawn(async move {
                while let Some(Ok(msg)) = stream.next().await {
                    if let Message::Text(text) = msg
                        && in_tx.send(text.as_str().to_owned()).is_err()
                    {
                        return;
                    }
                }
            });
            Ok(FrameLink { outgoing, incoming })
        })
    }
}

/// The platform audio device module of the shared `libwebrtc` factory.
pub struct PlatformAudioDevices;

fn calling_choice(choice: &DeviceChoice) -> calling::devices::DeviceChoice {
    match choice {
        DeviceChoice::SystemDefault => calling::devices::DeviceChoice::SystemDefault,
        DeviceChoice::Device(key) => calling::devices::DeviceChoice::Device(key.clone()),
    }
}

fn core_device(device: calling::devices::AudioDevice) -> AudioDevice {
    AudioDevice {
        index: device.index,
        key: device.key(),
        name: device.name,
    }
}

impl CallAudioDevices for PlatformAudioDevices {
    fn open(&self) {
        let _ = calling::devices::shared_factory();
    }

    fn list(&self) -> DeviceLists {
        let lists = calling::devices::list_devices(&calling::devices::shared_factory());
        DeviceLists {
            inputs: lists.inputs.into_iter().map(core_device).collect(),
            outputs: lists.outputs.into_iter().map(core_device).collect(),
        }
    }

    fn select_input(&self, choice: &DeviceChoice) -> bool {
        let factory = calling::devices::shared_factory();
        calling::devices::select_input(&factory, &calling_choice(choice))
    }

    fn select_output(&self, choice: &DeviceChoice) -> bool {
        let factory = calling::devices::shared_factory();
        calling::devices::select_output(&factory, &calling_choice(choice))
    }

    /// The capture hook Teams arms for the device track; the meeting keeps one outgoing track.
    fn set_mic_settings(&self, settings: &MicSettings) {
        calling::noise_stage::apply_for_outgoing(calling_mic_settings(settings), true);
    }
}

/// The **Hub**'s noise suppression choice as engine mic settings. Auto and Low both switch noise
/// suppression on (the engine has no WebRTC-only level any more); Off keeps gain control and
/// echo cancellation.
fn calling_mic_settings(settings: &MicSettings) -> calling::MicSettings {
    calling::MicSettings {
        auto_gain: true,
        noise_suppression: settings.noise_suppression != NoiseSuppression::Off,
        music_mode: settings.music_mode,
        ..calling::MicSettings::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hub_noise_suppression_off_keeps_gain_and_echo_cancellation() {
        let off = calling_mic_settings(&MicSettings {
            noise_suppression: NoiseSuppression::Off,
            music_mode: false,
        });
        assert!(off.uses_device_track());
        assert!(!off.ml_noise_suppression());
        assert!(off.device_track_options().auto_gain_control);
        let apm = off.apm_config();
        assert!(apm.echo_canceller && apm.gain_controller);
    }
}
