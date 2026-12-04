//! SIP softphone `CallProvider` seam (ADR-0008).
//! Secret keys, the fake registrar, and the fake `CallProvider` stay the Hub doubles.
//! A local audio-only loopback delivers **Call** samples to a virtual sink, with no registrar.

use std::collections::HashMap;
use xbabel_core::{
    AccountId, CallProvider, CallState, ProviderError, SessionHealth, SipEndpointConfig,
};

pub fn sip_secret_key(account_id: &AccountId, endpoint_id: &str) -> String {
    format!("sip:{}:{}", account_id.0, endpoint_id)
}

/// Minimal registrar seam so Hub tests never need a live PBX.
pub trait SipRegistrar {
    fn register(
        &mut self,
        endpoint: &SipEndpointConfig,
        password: &str,
    ) -> Result<(), ProviderError>;
    fn unregister(&mut self, endpoint_id: &str) -> Result<(), ProviderError>;
    fn health(&self, endpoint_id: &str) -> Option<SessionHealth>;
}

#[derive(Debug, Default)]
pub struct FakeSipRegistrar {
    health: HashMap<String, SessionHealth>,
    pub last_password: HashMap<String, String>,
}

impl SipRegistrar for FakeSipRegistrar {
    fn register(
        &mut self,
        endpoint: &SipEndpointConfig,
        password: &str,
    ) -> Result<(), ProviderError> {
        if endpoint.registrar.trim().is_empty() || endpoint.username.trim().is_empty() {
            return Err(ProviderError::new(
                "SIP registrar und username sind Pflicht",
            ));
        }
        if password.is_empty() {
            return Err(ProviderError::new("SIP password fehlt"));
        }
        self.last_password
            .insert(endpoint.id.clone(), password.to_string());
        self.health
            .insert(endpoint.id.clone(), SessionHealth::Connected);
        Ok(())
    }

    fn unregister(&mut self, endpoint_id: &str) -> Result<(), ProviderError> {
        self.health
            .insert(endpoint_id.to_string(), SessionHealth::Offline);
        Ok(())
    }

    fn health(&self, endpoint_id: &str) -> Option<SessionHealth> {
        self.health.get(endpoint_id).copied()
    }
}

/// In-memory SIP `CallProvider` for Hub tests (no RTP / no live PBX).
#[derive(Debug)]
pub struct FakeSipCallProvider {
    pub account_id: AccountId,
    pub state: Option<CallState>,
    pub muted: bool,
    pub last_target: Option<String>,
}

impl FakeSipCallProvider {
    pub fn new(account_id: AccountId) -> Self {
        Self {
            account_id,
            state: None,
            muted: false,
            last_target: None,
        }
    }

    pub fn ring_incoming(&mut self) {
        self.state = Some(CallState::RingingIncoming);
    }
}

impl CallProvider for FakeSipCallProvider {
    fn account_id(&self) -> &AccountId {
        &self.account_id
    }

    fn call_state(&self) -> Option<CallState> {
        self.state
    }

    fn place_call(&mut self, target: &str) -> Result<(), ProviderError> {
        if target.trim().is_empty() {
            return Err(ProviderError::new("SIP-Ziel fehlt"));
        }
        self.last_target = Some(target.to_string());
        self.state = Some(CallState::Dialing);
        // Fake answers immediately as Connected for Hub place_call flow.
        self.state = Some(CallState::Connected);
        Ok(())
    }

    fn answer(&mut self) -> Result<(), ProviderError> {
        self.state = Some(CallState::Connected);
        Ok(())
    }

    fn reject(&mut self) -> Result<(), ProviderError> {
        self.state = Some(CallState::Ended);
        Ok(())
    }

    fn hangup(&mut self) -> Result<(), ProviderError> {
        self.state = Some(CallState::Ended);
        self.muted = false;
        Ok(())
    }

    fn set_muted(&mut self, muted: bool) -> Result<(), ProviderError> {
        self.muted = muted;
        Ok(())
    }
}

/// Samples captured from a local loopback **Call**. This is not an OS device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VirtualSink {
    samples: Vec<i16>,
}

impl VirtualSink {
    pub fn samples(&self) -> &[i16] {
        &self.samples
    }

    pub fn sample_count(&self) -> usize {
        self.samples.len()
    }
}

/// G.711 μ-law (PCMU) round trip. The virtual sink hears the reconstructed sample, not the input PCM.
fn g711_roundtrip(sample: i16) -> i16 {
    ulaw_to_linear(linear_to_ulaw(sample))
}

fn linear_to_ulaw(sample: i16) -> u8 {
    const BIAS: i32 = 0x84;
    const CLIP: i32 = 32635;
    let mut magnitude = i32::from(sample);
    let sign = if magnitude < 0 {
        magnitude = -magnitude;
        0x80
    } else {
        0
    };
    if magnitude > CLIP {
        magnitude = CLIP;
    }
    magnitude += BIAS;
    let mut exponent = 7i32;
    let mut mask = 0x4000i32;
    while exponent > 0 && magnitude & mask == 0 {
        exponent -= 1;
        mask >>= 1;
    }
    let mantissa = (magnitude >> (exponent + 3)) & 0x0F;
    (!(sign | (exponent << 4) | mantissa)) as u8
}

fn ulaw_to_linear(ulaw: u8) -> i16 {
    const BIAS: i32 = 0x84;
    let ulaw = i32::from(!ulaw);
    let sign = ulaw & 0x80;
    let exponent = (ulaw >> 4) & 0x07;
    let mantissa = ulaw & 0x0F;
    let mut sample = ((mantissa << 3) + BIAS) << exponent;
    sample -= BIAS;
    if sign != 0 {
        sample = -sample;
    }
    sample as i16
}

/// One local audio-only endpoint. A pair places a loopback **Call** in-process.
#[derive(Debug)]
pub struct LocalEndpoint {
    samples: Vec<i16>,
}

impl LocalEndpoint {
    pub fn bind_audio_only(_name: &str) -> Self {
        Self {
            samples: Vec::new(),
        }
    }

    /// Hand one audio-only G.711 frame to the other local endpoint. No registrar and no OS device.
    pub fn place_audio_call(
        &self,
        callee: &mut LocalEndpoint,
        frame: &[i16],
    ) -> Result<(), ProviderError> {
        callee.samples.clear();
        callee
            .samples
            .extend(frame.iter().copied().map(g711_roundtrip));
        Ok(())
    }

    pub fn virtual_sink(&self) -> VirtualSink {
        VirtualSink {
            samples: self.samples.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_loopback_delivers_g711_samples_to_the_virtual_sink() {
        let mut callee = LocalEndpoint::bind_audio_only("bob");
        let caller = LocalEndpoint::bind_audio_only("alice");
        let mut frame = [0i16; 160];
        frame[0] = 321;
        frame[80] = -654;
        frame[159] = 1000;
        caller
            .place_audio_call(&mut callee, &frame)
            .expect("local loopback call");
        let sink = callee.virtual_sink();
        assert_eq!(sink.sample_count(), 160);
        // G.711 μ-law reconstruction. These literals are not the frame passed in.
        assert_eq!(sink.samples()[0], 324);
        assert_eq!(sink.samples()[1], 0);
        assert_eq!(sink.samples()[80], -652);
        assert_eq!(sink.samples()[159], 988);
    }

    #[test]
    fn fake_registrar_still_serves_hub_tests() {
        use xbabel_core::{AccountId, ContextKind, SessionHealth, SipEndpointConfig, SipTransport};

        let endpoint = SipEndpointConfig {
            id: "sip-1".into(),
            account_id: AccountId("hub-sip".into()),
            context: ContextKind::Work,
            name: "Desk".into(),
            enabled: true,
            registrar: "sip:pbx.example".into(),
            username: "100".into(),
            transport: SipTransport::Udp,
            stun_url: None,
        };
        let mut registrar = FakeSipRegistrar::default();
        registrar
            .register(&endpoint, "keyring-secret")
            .expect("hub register");
        assert_eq!(registrar.health("sip-1"), Some(SessionHealth::Connected));
    }

    #[test]
    fn fake_call_provider_still_serves_hub_tests() {
        use xbabel_core::{AccountId, CallProvider, CallState};

        let mut provider = FakeSipCallProvider::new(AccountId("hub-sip".into()));
        provider.place_call("sip:200@127.0.0.1").expect("hub place");
        assert_eq!(provider.call_state(), Some(CallState::Connected));
    }

    #[test]
    fn loopback_call_opens_no_sound_card_session_bus_or_registrar() {
        let before = process_media_resources();
        let mut callee = LocalEndpoint::bind_audio_only("bob");
        let caller = LocalEndpoint::bind_audio_only("alice");
        let mut frame = [0i16; 160];
        frame[0] = 321;
        caller
            .place_audio_call(&mut callee, &frame)
            .expect("local loopback call");
        let after = process_media_resources();
        assert_eq!(after.sound_cards, before.sound_cards);
        assert_eq!(after.session_buses, before.session_buses);
        assert_eq!(after.registrars, before.registrars);
    }

    struct ProcessMediaResources {
        sound_cards: Vec<String>,
        session_buses: Vec<String>,
        registrars: Vec<String>,
    }

    fn process_media_resources() -> ProcessMediaResources {
        let mut sound_cards = Vec::new();
        let mut socket_inodes = Vec::new();
        if let Ok(entries) = std::fs::read_dir("/proc/self/fd") {
            for entry in entries.flatten() {
                let Ok(target) = std::fs::read_link(entry.path()) else {
                    continue;
                };
                let text = target.to_string_lossy();
                if text.contains("/dev/snd") || text.contains("/dev/dsp") {
                    sound_cards.push(text.into_owned());
                } else if let Some(inode) = text
                    .strip_prefix("socket:[")
                    .and_then(|rest| rest.strip_suffix(']'))
                {
                    socket_inodes.push(inode.to_string());
                }
            }
        }
        sound_cards.sort();
        socket_inodes.sort();

        let mut session_buses = Vec::new();
        if let Ok(table) = std::fs::read_to_string("/proc/self/net/unix") {
            for line in table.lines() {
                if !line_mentions_inode(line, &socket_inodes) {
                    continue;
                }
                let lower = line.to_ascii_lowercase();
                if lower.contains("dbus")
                    || lower.ends_with("/bus")
                    || lower.contains("pulse")
                    || lower.contains("pipewire")
                {
                    if lower.contains("pulse") || lower.contains("pipewire") {
                        sound_cards.push(line.to_string());
                    } else {
                        session_buses.push(line.to_string());
                    }
                }
            }
        }
        sound_cards.sort();
        session_buses.sort();

        let mut registrars = Vec::new();
        for path in [
            "/proc/self/net/udp",
            "/proc/self/net/udp6",
            "/proc/self/net/tcp",
            "/proc/self/net/tcp6",
        ] {
            let Ok(table) = std::fs::read_to_string(path) else {
                continue;
            };
            for line in table.lines() {
                if line_mentions_inode(line, &socket_inodes) {
                    registrars.push(line.to_string());
                }
            }
        }
        registrars.sort();

        ProcessMediaResources {
            sound_cards,
            session_buses,
            registrars,
        }
    }

    fn line_mentions_inode(line: &str, inodes: &[String]) -> bool {
        line.split_whitespace()
            .any(|field| inodes.iter().any(|inode| field == inode))
    }
}
