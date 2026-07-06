//! Tuning orchestration: set LNB → send DiSEqC switch → apply S2API props.

use serde::{Deserialize, Serialize};

use super::ioctls;
use super::lnb::Lnb;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Polarization {
    /// Vertical / right-circular → 13 V
    V,
    /// Horizontal / left-circular → 18 V
    H,
    /// Right-circular (Ka-band) → 13 V
    R,
    /// Left-circular (Ka-band) → 18 V
    L,
}

impl Polarization {
    pub fn voltage(self) -> i32 {
        match self {
            Self::V | Self::R => ioctls::SEC_VOLTAGE_13,
            Self::H | Self::L => ioctls::SEC_VOLTAGE_18,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DeliverySystem {
    DvbS,
    DvbS2,
    DvbT,
    DvbC,
    Atsc,
}

impl DeliverySystem {
    pub fn as_dtv(self) -> u32 {
        match self {
            Self::DvbS => ioctls::SYS_DVBS,
            Self::DvbS2 => ioctls::SYS_DVBS2,
            Self::DvbT => ioctls::SYS_DVBT,
            Self::DvbC => ioctls::SYS_DVBC_ANNEX_AC,
            Self::Atsc => ioctls::SYS_ATSC,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Modulation {
    /// QPSK (standard DVB-S / low-order DVB-S2)
    Qpsk,
    /// 8PSK (higher-order DVB-S2)
    Psk8,
    Qam16,
    Qam64,
    Qam256,
    Auto,
}

impl Modulation {
    pub fn as_dtv(self) -> u32 {
        match self {
            Self::Qpsk => ioctls::MOD_QPSK,
            Self::Psk8 => ioctls::MOD_PSK_8,
            Self::Qam16 => ioctls::MOD_QAM_16,
            Self::Qam64 => ioctls::MOD_QAM_64,
            Self::Qam256 => ioctls::MOD_QAM_256,
            Self::Auto => ioctls::MOD_QAM_AUTO,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fec {
    None,
    R1_2,
    R2_3,
    R3_4,
    R3_5,
    R4_5,
    R5_6,
    R7_8,
    R8_9,
    R9_10,
    Auto,
}

impl Fec {
    pub fn as_dtv(self) -> u32 {
        match self {
            Self::None => ioctls::FEC_NONE,
            Self::R1_2 => ioctls::FEC_1_2,
            Self::R2_3 => ioctls::FEC_2_3,
            Self::R3_4 => ioctls::FEC_3_4,
            Self::R3_5 => ioctls::FEC_3_5,
            Self::R4_5 => ioctls::FEC_4_5,
            Self::R5_6 => ioctls::FEC_5_6,
            Self::R7_8 => ioctls::FEC_7_8,
            Self::R8_9 => ioctls::FEC_8_9,
            Self::R9_10 => ioctls::FEC_9_10,
            Self::Auto => ioctls::FEC_AUTO,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rolloff {
    R035,
    R025,
    R020,
    Auto,
}

impl Rolloff {
    pub fn as_dtv(self) -> u32 {
        match self {
            Self::R035 => ioctls::ROLLOFF_35,
            Self::R025 => ioctls::ROLLOFF_25,
            Self::R020 => ioctls::ROLLOFF_20,
            Self::Auto => ioctls::ROLLOFF_AUTO,
        }
    }
}

/// Tuning parameters a frontend needs.
/// For DVB-S/S2 `polarization`, `lnb` and optional `diseqc_port` apply;
/// for DVB-T/C they are ignored.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TuneParams {
    pub delivery: DeliverySystem,
    /// Downlink frequency in Hz (for satellite: sat frequency, not IF).
    pub frequency_hz: u64,
    /// Satellite only: symbol rate in Baud.
    #[serde(default)]
    pub symbol_rate_hz: Option<u32>,
    /// Satellite only.
    #[serde(default)]
    pub polarization: Option<Polarization>,
    /// Satellite only. Default = Universal Ku.
    #[serde(default)]
    pub lnb: Option<Lnb>,
    /// Satellite only: DiSEqC 1.0 committed-switch port (0..=3).
    #[serde(default)]
    pub diseqc_port: Option<u8>,
    #[serde(default = "default_modulation")]
    pub modulation: Modulation,
    #[serde(default = "default_fec")]
    pub fec: Fec,
    #[serde(default = "default_rolloff")]
    pub rolloff: Rolloff,
}

fn default_modulation() -> Modulation {
    Modulation::Auto
}

fn default_fec() -> Fec {
    Fec::Auto
}

fn default_rolloff() -> Rolloff {
    Rolloff::Auto
}

/// Build a DiSEqC 1.0 committed-switch message:
///   `E0 10 38 <flags>` with port + voltage + tone encoded in flags.
pub fn committed_switch_msg(port: u8, high_voltage: bool, tone_high: bool) -> [u8; 4] {
    let flags = 0xF0
        | ((port & 0x03) << 2)
        | (u8::from(high_voltage) << 1)
        | u8::from(tone_high);
    [0xE0, 0x10, 0x38, flags]
}