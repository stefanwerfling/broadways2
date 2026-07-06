//! High-level wrapper around `/dev/dvb/adapterN/frontendM`.

use std::ffi::CStr;
use std::fs::OpenOptions;
use std::os::fd::AsRawFd;
use std::os::raw::c_uint;
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result};

use super::adapter_path;
use super::ioctls;
use super::lnb::Lnb;
use super::tune::{committed_switch_msg, DeliverySystem, TuneParams};

pub struct FrontendDevice {
    file: std::fs::File,
}

pub struct FrontendInfo {
    pub name: String,
    pub kind: FrontendKind,
    pub frequency_min_hz: u32,
    pub frequency_max_hz: u32,
    pub symbol_rate_min: u32,
    pub symbol_rate_max: u32,
    pub caps: Vec<&'static str>,
}

pub enum FrontendKind {
    DvbS,
    DvbT,
    DvbC,
    Atsc,
}

#[derive(Default)]
pub struct FrontendStatus {
    pub has_signal: bool,
    pub has_carrier: bool,
    pub has_viterbi: bool,
    pub has_sync: bool,
    pub has_lock: bool,
    pub signal_strength_pct: u8,
    pub snr_pct: u8,
    pub ber: u32,
    pub uncorrected_blocks: u32,
}

impl FrontendDevice {
    pub fn open(adapter: u8, n: u8) -> Result<Self> {
        let path = adapter_path(adapter, "frontend", n);
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&path)
            .with_context(|| format!("could not open {path}"))?;
        Ok(Self { file })
    }

    pub fn info(&self) -> Result<FrontendInfo> {
        let mut info = ioctls::dvb_frontend_info::default();
        // SAFETY: valid DVB frontend fd; kernel writes into `info`.
        unsafe {
            ioctls::fe_get_info(self.file.as_raw_fd(), &mut info)
                .context("FE_GET_INFO failed")?;
        }

        let name = CStr::from_bytes_until_nul(&info.name)
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|_| "unknown".to_string());

        let kind = match info.fe_type {
            ioctls::FE_QPSK => FrontendKind::DvbS,
            ioctls::FE_QAM => FrontendKind::DvbC,
            ioctls::FE_OFDM => FrontendKind::DvbT,
            ioctls::FE_ATSC => FrontendKind::Atsc,
            other => anyhow::bail!("unknown frontend type: {other}"),
        };

        Ok(FrontendInfo {
            name,
            kind,
            frequency_min_hz: info.frequency_min,
            frequency_max_hz: info.frequency_max,
            symbol_rate_min: info.symbol_rate_min,
            symbol_rate_max: info.symbol_rate_max,
            caps: decode_caps(info.caps),
        })
    }

    pub fn status(&self) -> Result<FrontendStatus> {
        let mut st: c_uint = 0;
        let mut strength: u16 = 0;
        let mut snr: u16 = 0;
        let mut ber: u32 = 0;
        let mut uncorr: u32 = 0;

        // SAFETY: all destinations are stack values of matching type.
        // Signal/SNR/BER/UNC are optional on some frontends — we ignore
        // their errors and keep the default (0).
        unsafe {
            ioctls::fe_read_status(self.file.as_raw_fd(), &mut st)
                .context("FE_READ_STATUS failed")?;
            let _ = ioctls::fe_read_signal_strength(self.file.as_raw_fd(), &mut strength);
            let _ = ioctls::fe_read_snr(self.file.as_raw_fd(), &mut snr);
            let _ = ioctls::fe_read_ber(self.file.as_raw_fd(), &mut ber);
            let _ = ioctls::fe_read_uncorrected_blocks(self.file.as_raw_fd(), &mut uncorr);
        }

        Ok(FrontendStatus {
            has_signal: st & ioctls::FE_HAS_SIGNAL != 0,
            has_carrier: st & ioctls::FE_HAS_CARRIER != 0,
            has_viterbi: st & ioctls::FE_HAS_VITERBI != 0,
            has_sync: st & ioctls::FE_HAS_SYNC != 0,
            has_lock: st & ioctls::FE_HAS_LOCK != 0,
            signal_strength_pct: ((strength as u32 * 100) / u16::MAX as u32) as u8,
            snr_pct: ((snr as u32 * 100) / u16::MAX as u32) as u8,
            ber,
            uncorrected_blocks: uncorr,
        })
    }

    // ── LNB control ──────────────────────────────────────────────

    pub fn set_voltage(&self, voltage: i32) -> Result<()> {
        // SAFETY: fd is valid; `voltage` is a SEC_VOLTAGE_* enum value.
        unsafe {
            ioctls::fe_set_voltage(self.file.as_raw_fd(), voltage)
                .context("FE_SET_VOLTAGE failed")?;
        }
        Ok(())
    }

    pub fn set_tone(&self, on: bool) -> Result<()> {
        let mode = if on { ioctls::SEC_TONE_ON } else { ioctls::SEC_TONE_OFF };
        // SAFETY: fd is valid, mode is SEC_TONE_ON/OFF.
        unsafe {
            ioctls::fe_set_tone(self.file.as_raw_fd(), mode)
                .context("FE_SET_TONE failed")?;
        }
        Ok(())
    }

    pub fn send_diseqc(&self, msg: &[u8]) -> Result<()> {
        anyhow::ensure!(
            (1..=6).contains(&msg.len()),
            "DiSEqC message must be 1..6 bytes, got {}",
            msg.len()
        );
        let mut cmd = ioctls::dvb_diseqc_master_cmd {
            msg: [0; 6],
            msg_len: msg.len() as u8,
        };
        cmd.msg[..msg.len()].copy_from_slice(msg);
        // SAFETY: `cmd` is a stack-allocated struct of the expected size.
        unsafe {
            ioctls::fe_diseqc_send_master_cmd(self.file.as_raw_fd(), &cmd)
                .context("FE_DISEQC_SEND_MASTER_CMD failed")?;
        }
        Ok(())
    }

    // ── Tuning ───────────────────────────────────────────────────

    /// Full tuning sequence: set LNB, switch DiSEqC, load S2API properties,
    /// then wait up to 5 s for lock. Missing lock is not an error — the
    /// caller decides about retry based on `status()`.
    pub fn tune(&self, params: &TuneParams) -> Result<()> {
        let sat_freq = params.frequency_hz;
        // DTV_FREQUENCY expects kHz for satellite (IF after LNB),
        // Hz for DVB-T/C/ATSC.
        let (dtv_freq, tone_high, voltage) = match params.delivery {
            DeliverySystem::DvbS | DeliverySystem::DvbS2 => {
                let lnb = params.lnb.unwrap_or(Lnb::UNIVERSAL_KU);
                let pol = params
                    .polarization
                    .context("polarization is required for DVB-S/S2")?;
                let (if_hz, tone_high) = lnb.intermediate(sat_freq);
                self.set_voltage(pol.voltage())?;
                self.set_tone(tone_high)?;
                if let Some(port) = params.diseqc_port {
                    anyhow::ensure!(port < 4, "diseqc_port must be 0..=3");
                    let msg = committed_switch_msg(
                        port,
                        pol.voltage() == ioctls::SEC_VOLTAGE_18,
                        tone_high,
                    );
                    self.send_diseqc(&msg)?;
                    // Wait ~50 ms after DiSEqC so the switch can act.
                    thread::sleep(Duration::from_millis(60));
                }
                (if_hz / 1000, tone_high, pol.voltage())
            }
            DeliverySystem::DvbT | DeliverySystem::DvbC | DeliverySystem::Atsc => {
                // No LNB, no tone — frequency passes through as Hz.
                let hz = u32::try_from(params.frequency_hz)
                    .context("frequency exceeds u32-Hz range (>4.29 GHz)")?;
                self.set_voltage(ioctls::SEC_VOLTAGE_OFF).ok();
                self.set_tone(false).ok();
                (hz, false, ioctls::SEC_VOLTAGE_OFF)
            }
        };

        self.apply_dtv_properties(params, dtv_freq, tone_high, voltage)?;

        // Wait for lock (best-effort, 5 s window with 100 ms poll).
        for _ in 0..50 {
            if self.status().map(|s| s.has_lock).unwrap_or(false) {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
        Ok(())
    }

    fn apply_dtv_properties(
        &self,
        params: &TuneParams,
        dtv_frequency: u32,
        tone_high: bool,
        voltage_sec: i32,
    ) -> Result<()> {
        // Properties in canonical order: CLEAR first, then delivery system,
        // then detail parameters, TUNE last.
        let mut props: Vec<ioctls::dtv_property> = Vec::with_capacity(12);
        props.push(ioctls::dtv_property::cmd_only(ioctls::DTV_CLEAR));
        props.push(ioctls::dtv_property::u32_value(
            ioctls::DTV_DELIVERY_SYSTEM,
            params.delivery.as_dtv(),
        ));
        // DTV_FREQUENCY: kHz for satellite, Hz for DVB-T/C/ATSC. The
        // caller has already normalized `dtv_frequency` to the right unit.
        props.push(ioctls::dtv_property::u32_value(
            ioctls::DTV_FREQUENCY,
            dtv_frequency,
        ));
        props.push(ioctls::dtv_property::u32_value(
            ioctls::DTV_MODULATION,
            params.modulation.as_dtv(),
        ));
        if matches!(params.delivery, DeliverySystem::DvbS | DeliverySystem::DvbS2) {
            props.push(ioctls::dtv_property::u32_value(
                ioctls::DTV_SYMBOL_RATE,
                params.symbol_rate_hz.context("symbol_rate_hz is required")?,
            ));
            props.push(ioctls::dtv_property::u32_value(
                ioctls::DTV_INNER_FEC,
                params.fec.as_dtv(),
            ));
            props.push(ioctls::dtv_property::u32_value(
                ioctls::DTV_VOLTAGE,
                match voltage_sec {
                    v if v == ioctls::SEC_VOLTAGE_13 => 0,
                    v if v == ioctls::SEC_VOLTAGE_18 => 1,
                    _ => 2,
                },
            ));
            props.push(ioctls::dtv_property::u32_value(
                ioctls::DTV_TONE,
                if tone_high { 0 } else { 1 },
            ));
        }
        if matches!(params.delivery, DeliverySystem::DvbS2) {
            props.push(ioctls::dtv_property::u32_value(
                ioctls::DTV_ROLLOFF,
                params.rolloff.as_dtv(),
            ));
            props.push(ioctls::dtv_property::u32_value(
                ioctls::DTV_PILOT,
                ioctls::PILOT_AUTO,
            ));
        }
        props.push(ioctls::dtv_property::cmd_only(ioctls::DTV_TUNE));

        let container = ioctls::dtv_properties {
            num: props.len() as u32,
            props: props.as_mut_ptr(),
        };

        // SAFETY: `container.props` points into the Vec, which stays alive
        // until after the ioctl call. Kernel reads `num` elements.
        unsafe {
            ioctls::fe_set_property(self.file.as_raw_fd(), &container)
                .context("FE_SET_PROPERTY failed")?;
        }
        // props must live until here.
        drop(props);
        Ok(())
    }
}

fn decode_caps(caps: c_uint) -> Vec<&'static str> {
    let mut out = Vec::new();
    let table: &[(c_uint, &'static str)] = &[
        (ioctls::FE_CAN_INVERSION_AUTO, "INVERSION_AUTO"),
        (ioctls::FE_CAN_FEC_1_2, "FEC_1_2"),
        (ioctls::FE_CAN_FEC_2_3, "FEC_2_3"),
        (ioctls::FE_CAN_FEC_3_4, "FEC_3_4"),
        (ioctls::FE_CAN_FEC_4_5, "FEC_4_5"),
        (ioctls::FE_CAN_FEC_5_6, "FEC_5_6"),
        (ioctls::FE_CAN_FEC_6_7, "FEC_6_7"),
        (ioctls::FE_CAN_FEC_7_8, "FEC_7_8"),
        (ioctls::FE_CAN_FEC_8_9, "FEC_8_9"),
        (ioctls::FE_CAN_FEC_AUTO, "FEC_AUTO"),
        (ioctls::FE_CAN_QPSK, "QPSK"),
        (ioctls::FE_CAN_QAM_16, "QAM_16"),
        (ioctls::FE_CAN_QAM_32, "QAM_32"),
        (ioctls::FE_CAN_QAM_64, "QAM_64"),
        (ioctls::FE_CAN_QAM_128, "QAM_128"),
        (ioctls::FE_CAN_QAM_256, "QAM_256"),
        (ioctls::FE_CAN_QAM_AUTO, "QAM_AUTO"),
        (ioctls::FE_CAN_HIERARCHY_AUTO, "HIERARCHY_AUTO"),
        (ioctls::FE_CAN_8VSB, "8VSB"),
        (ioctls::FE_CAN_16VSB, "16VSB"),
    ];
    for (bit, name) in table {
        if caps & bit != 0 {
            out.push(*name);
        }
    }
    out
}