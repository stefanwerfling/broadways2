//! LNB modelling: converts a downlink satellite frequency to the
//! intermediate frequency the tuner sees, and decides whether the
//! 22 kHz tone (high band) must be enabled.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Lnb {
    pub lof_lo_hz: u64,
    pub lof_hi_hz: u64,
    pub switch_hz: u64,
}

impl Lnb {
    /// Universal Ku-band LNB (Astra 19.2°E and typical Ku feeds).
    pub const UNIVERSAL_KU: Self = Self {
        lof_lo_hz: 9_750_000_000,
        lof_hi_hz: 10_600_000_000,
        switch_hz: 11_700_000_000,
    };

    /// C-band LNB (low band only).
    pub const C_BAND: Self = Self {
        lof_lo_hz: 5_150_000_000,
        lof_hi_hz: 5_150_000_000,
        switch_hz: u64::MAX,
    };

    /// Compute intermediate frequency and tone-flag for a downlink freq.
    /// `sat_hz` is the actual satellite downlink frequency.
    pub fn intermediate(&self, sat_hz: u64) -> (u32, bool) {
        if sat_hz >= self.switch_hz {
            ((sat_hz - self.lof_hi_hz) as u32, true)
        } else {
            ((sat_hz - self.lof_lo_hz) as u32, false)
        }
    }
}

impl Default for Lnb {
    fn default() -> Self {
        Self::UNIVERSAL_KU
    }
}