//! Voice switched off at build time: the items of `aurora-voice` that the
//! viewer uses, with a [`VoiceSession`] that never connects.
//!
//! The viewer is built without voice with
//! `cargo build -p aurora-viewer --no-default-features`: its `voice` feature
//! (on by default) is what brings in `aurora-voice`, and with it WebRTC and
//! the Opus codec. Without the feature, `main.rs` names this crate
//! `aurora_voice`, so the viewer's code compiles unchanged against it.
//!
//! Every session reports [`VoiceStatus::Unsupported`] from the start: the
//! voice light stays down and the status line reads "Voice not supported:
//! not included in this build". Nothing is sent or received, and no thread
//! is started.
//!
//! Keep the items and their signatures the same as `aurora-voice`'s public
//! ones that the viewer uses: a change there that the viewer picks up fails
//! the build without voice until it is mirrored here.

use aurora_audio::{MicCapture, VoiceSink};
use glam::{DVec3, Quat};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use uuid::Uuid;

pub mod protocol;

pub use protocol::{ChannelKind, is_webrtc_voice_server};

/// The status every session reports.
const NOT_IN_THIS_BUILD: &str = "not included in this build";

/// Connection state of a voice session (as `aurora-voice`'s).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VoiceStatus {
    Connecting,
    Connected,
    Unsupported(String),
    ChannelFull,
    ChannelLocked,
    Error(String),
    Disconnected,
}

/// Everything needed to join a voice channel (as `aurora-voice`'s).
#[derive(Debug, Clone)]
pub struct VoiceConnectParams {
    pub provision_cap_url: String,
    pub signaling_cap_url: Option<String>,
    pub agent_id: Uuid,
    pub voice_server_type: String,
    pub channel: ChannelKind,
    pub grid: String,
    pub stun_servers: Option<Vec<String>>,
}

/// A participant of a voice channel (as `aurora-voice`'s). No session here
/// ever has one.
#[derive(Debug, Clone, PartialEq)]
pub struct Participant {
    pub agent_id: Uuid,
    pub level: f32,
    pub speaking: bool,
    pub moderator_muted: bool,
}

/// Largest accepted [`VoiceSession::set_mic_gain`] value (as `aurora-voice`'s).
pub const MAX_MIC_GAIN: f32 = 4.0;

/// Level above which a voice counts as speaking (as `aurora-voice`'s): the
/// name tags and the demo use it without voice too.
pub const SPEAKING_AUDIO_LEVEL: f32 = 0.30;

/// The HTTP client voice would use. Kept so the viewer builds; never used.
#[derive(Clone)]
pub struct VoiceHttp;

impl VoiceHttp {
    pub fn shared(_client: reqwest::Client, _runtime: tokio::runtime::Handle) -> VoiceHttp {
        VoiceHttp
    }

    pub fn of_one_session(_client: reqwest::Client) -> VoiceHttp {
        VoiceHttp
    }
}

/// A voice session that never connects.
pub struct VoiceSession {
    primary: AtomicBool,
    has_mic: AtomicBool,
    gain: Mutex<f32>,
}

impl std::fmt::Debug for VoiceSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VoiceSession").field("status", &self.status()).finish()
    }
}

impl VoiceSession {
    /// Logs once per session that voice is not in this build; connects to
    /// nothing.
    pub fn connect(_http: VoiceHttp, params: VoiceConnectParams, _sink: VoiceSink) -> VoiceSession {
        log::info!("voice: not included in this build ({:?} not joined)", params.channel);
        VoiceSession {
            primary: AtomicBool::new(true),
            has_mic: AtomicBool::new(false),
            gain: Mutex::new(1.0),
        }
    }

    pub fn status(&self) -> VoiceStatus {
        VoiceStatus::Unsupported(NOT_IN_THIS_BUILD.to_owned())
    }

    pub fn participants(&self) -> Vec<Participant> {
        Vec::new()
    }

    /// The microphone is dropped here: nothing would read it.
    pub fn set_mic(&self, mic: Option<MicCapture>) {
        self.has_mic.store(mic.is_some(), Ordering::Relaxed);
    }

    pub fn has_mic(&self) -> bool {
        self.has_mic.load(Ordering::Relaxed)
    }

    pub fn set_transmit(&self, _on: bool) {}

    pub fn is_transmitting(&self) -> bool {
        false
    }

    pub fn set_mic_gain(&self, gain: f32) {
        if let Ok(mut g) = self.gain.lock() {
            *g = if gain.is_finite() { gain.clamp(0.0, MAX_MIC_GAIN) } else { 1.0 };
        }
    }

    pub fn mic_gain(&self) -> f32 {
        self.gain.lock().map_or(1.0, |g| *g)
    }

    pub fn own_level(&self) -> f32 {
        0.0
    }

    pub fn own_speaking(&self) -> bool {
        false
    }

    pub fn set_primary(&self, primary: bool) {
        self.primary.store(primary, Ordering::Relaxed);
    }

    pub fn is_primary(&self) -> bool {
        self.primary.load(Ordering::Relaxed)
    }

    pub fn set_position(&self, _avatar_pos: DVec3, _avatar_rot: Quat, _listener_pos: DVec3, _listener_rot: Quat) {}

    pub fn set_user_volume(&self, _id: Uuid, _volume: f32) {}

    pub fn set_receive_volume(&self, _volume: f32) {}

    pub fn set_user_mute(&self, _id: Uuid, _mute: bool) {}

    pub fn disconnect(self) -> Closing {
        Closing
    }

    pub fn close_for_exit(self) -> ExitWait {
        ExitWait
    }
}

/// A session left: here there is never anything to wait for.
#[must_use = "the viewer waits for a session still closing before it exits"]
pub struct Closing;

impl Closing {
    pub fn is_finished(&self) -> bool {
        true
    }
}

/// The sessions closed for the viewer's exit: here none has a thread.
#[derive(Default)]
#[must_use = "the viewer waits for the sessions' threads before it exits"]
pub struct ExitWait;

impl ExitWait {
    pub fn with(self, _closing: impl IntoIterator<Item = Closing>) -> Self {
        self
    }

    pub fn wait(self, _timeout: Duration) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn webrtc_servers_are_still_recognised() {
        assert!(is_webrtc_voice_server(" WebRTC "));
        assert!(!is_webrtc_voice_server(""));
        assert!(!is_webrtc_voice_server(protocol::VIVOX_VOICE_SERVER_TYPE));
    }

    #[test]
    fn closing_and_exit_never_wait() {
        let closing = Closing;
        assert!(closing.is_finished());
        assert!(ExitWait.with([closing]).wait(Duration::ZERO));
    }
}
