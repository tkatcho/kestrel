//! Windows-first hardware screen capture, GPU/software video codec negotiation,
//! and low-latency Opus audio (In-Band FEC + PLC/DRED + AEC + denoise).

use kestrel_proto::wire::CodecKind;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WindowsCaptureBackend {
    DxgiDesktopDuplication,
    WindowsGraphicsCapture,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CodecCapabilities {
    pub hw_encode: [bool; 3], // [AV1, HEVC, H264]
    pub hw_decode: [bool; 3], // [AV1, HEVC, H264]
}

impl CodecCapabilities {
    const fn idx(codec: CodecKind) -> usize {
        match codec {
            CodecKind::Av1 => 0,
            CodecKind::Hevc => 1,
            CodecKind::H264 => 2,
        }
    }

    #[must_use]
    pub const fn supports_hw_encode(&self, codec: CodecKind) -> bool {
        self.hw_encode[Self::idx(codec)]
    }

    #[must_use]
    pub const fn supports_hw_decode(&self, codec: CodecKind) -> bool {
        self.hw_decode[Self::idx(codec)]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NegotiatedVideoCodec {
    pub codec: CodecKind,
    pub sender_hardware: bool,
}

/// Negotiates the best mutually decodable codec across sender + all active viewers.
/// Prefers hardware AV1 -> HEVC -> H.264; falls back gracefully to software encoding
/// when a GPU encoder is unavailable (matching Fluxer's resilience model).
#[must_use]
pub fn negotiate_video_codec(
    sender: &CodecCapabilities,
    viewers: &[CodecCapabilities],
) -> NegotiatedVideoCodec {
    let preference = [CodecKind::Av1, CodecKind::Hevc, CodecKind::H264];

    // 1. Best codec with hardware encode on sender AND hardware decode on every viewer
    for codec in preference {
        if sender.supports_hw_encode(codec) && viewers.iter().all(|v| v.supports_hw_decode(codec)) {
            return NegotiatedVideoCodec {
                codec,
                sender_hardware: true,
            };
        }
    }

    // 2. Any codec sender can hardware-encode (viewers without HW decode use fast SW decode like dav1d)
    for codec in preference {
        if sender.supports_hw_encode(codec) {
            return NegotiatedVideoCodec {
                codec,
                sender_hardware: true,
            };
        }
    }

    // 3. Software fallback (H.264 / OpenH264 universally decodable)
    NegotiatedVideoCodec {
        codec: CodecKind::H264,
        sender_hardware: false,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioPipelineConfig {
    pub sample_rate_hz: u32,
    pub frame_ms: u16,
    pub opus_bitrate_kbps: u16,
    pub in_band_fec: bool,
    pub packet_loss_concealment: bool,
    pub echo_cancellation: bool,
    pub noise_suppression: bool,
}

impl Default for AudioPipelineConfig {
    fn default() -> Self {
        Self {
            sample_rate_hz: 48_000,
            frame_ms: 20,
            opus_bitrate_kbps: 128,
            in_band_fec: true,
            packet_loss_concealment: true,
            echo_cancellation: true,
            noise_suppression: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negotiates_av1_when_all_support_hw_and_falls_back_to_hevc_or_sw() {
        let rtx40 = CodecCapabilities {
            hw_encode: [true, true, true],
            hw_decode: [true, true, true],
        };
        let older_gpu = CodecCapabilities {
            hw_encode: [false, true, true],
            hw_decode: [false, true, true],
        };
        let cpu_only = CodecCapabilities {
            hw_encode: [false, false, false],
            hw_decode: [false, false, false],
        };

        assert_eq!(
            negotiate_video_codec(&rtx40, &[rtx40]),
            NegotiatedVideoCodec {
                codec: CodecKind::Av1,
                sender_hardware: true
            }
        );
        assert_eq!(
            negotiate_video_codec(&rtx40, &[rtx40, older_gpu]),
            NegotiatedVideoCodec {
                codec: CodecKind::Hevc,
                sender_hardware: true
            }
        );
        assert_eq!(
            negotiate_video_codec(&cpu_only, &[rtx40]),
            NegotiatedVideoCodec {
                codec: CodecKind::H264,
                sender_hardware: false
            }
        );
    }
}
