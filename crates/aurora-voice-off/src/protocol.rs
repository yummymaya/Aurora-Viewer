//! The voice protocol items the viewer reads without a session (as
//! `aurora-voice`'s `protocol` module).

/// `SimulatorFeatures["VoiceServerType"]` of a WebRTC region.
pub const WEBRTC_VOICE_SERVER_TYPE: &str = "webrtc";
/// `SimulatorFeatures["VoiceServerType"]` of a Vivox region.
pub const VIVOX_VOICE_SERVER_TYPE: &str = "vivox";

/// Which voice channel to join (as `aurora-voice`'s).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChannelKind {
    Local { parcel_local_id: Option<i32> },
    Multiagent { channel_id: String, credentials: String },
}

/// `true` when the region's `SimulatorFeatures["VoiceServerType"]` selects
/// WebRTC, as in `aurora-voice`: the viewer still tells a WebRTC region from
/// a Vivox one, and a WebRTC region reaches a session that says voice is not
/// in this build.
pub fn is_webrtc_voice_server(voice_server_type: &str) -> bool {
    voice_server_type.trim().eq_ignore_ascii_case(WEBRTC_VOICE_SERVER_TYPE)
}
