//! Raw ioctl definitions for the Linux DVB API.
//!
//! Values from `include/linux/dvb/frontend.h` and `dmx.h`.
//! v3 API (`FE_SET_FRONTEND`, `dvb_frontend_parameters`) for legacy tuners,
//! S2API (`FE_SET_PROPERTY`, `dtv_property`) for DVB-S2 and later.

#![allow(non_camel_case_types)]
#![allow(dead_code)]

use std::os::raw::{c_int, c_uint};

// ─── FE_TYPE (from fe_type_t) ───────────────────────────────────────
pub const FE_QPSK: c_int = 0; // DVB-S / DVB-S2
pub const FE_QAM: c_int = 1; // DVB-C
pub const FE_OFDM: c_int = 2; // DVB-T
pub const FE_ATSC: c_int = 3; // ATSC

// ─── FE_CAPS bits ───────────────────────────────────────────────────
pub const FE_CAN_INVERSION_AUTO: c_uint = 0x1;
pub const FE_CAN_FEC_1_2: c_uint = 0x2;
pub const FE_CAN_FEC_2_3: c_uint = 0x4;
pub const FE_CAN_FEC_3_4: c_uint = 0x8;
pub const FE_CAN_FEC_4_5: c_uint = 0x10;
pub const FE_CAN_FEC_5_6: c_uint = 0x20;
pub const FE_CAN_FEC_6_7: c_uint = 0x40;
pub const FE_CAN_FEC_7_8: c_uint = 0x80;
pub const FE_CAN_FEC_8_9: c_uint = 0x100;
pub const FE_CAN_FEC_AUTO: c_uint = 0x200;
pub const FE_CAN_QPSK: c_uint = 0x400;
pub const FE_CAN_QAM_16: c_uint = 0x800;
pub const FE_CAN_QAM_32: c_uint = 0x1000;
pub const FE_CAN_QAM_64: c_uint = 0x2000;
pub const FE_CAN_QAM_128: c_uint = 0x4000;
pub const FE_CAN_QAM_256: c_uint = 0x8000;
pub const FE_CAN_QAM_AUTO: c_uint = 0x10000;
pub const FE_CAN_HIERARCHY_AUTO: c_uint = 0x100000;
pub const FE_CAN_8VSB: c_uint = 0x200000;
pub const FE_CAN_16VSB: c_uint = 0x400000;

// ─── FE_STATUS bits ─────────────────────────────────────────────────
pub const FE_HAS_SIGNAL: c_uint = 0x01;
pub const FE_HAS_CARRIER: c_uint = 0x02;
pub const FE_HAS_VITERBI: c_uint = 0x04;
pub const FE_HAS_SYNC: c_uint = 0x08;
pub const FE_HAS_LOCK: c_uint = 0x10;
pub const FE_TIMEDOUT: c_uint = 0x20;
pub const FE_REINIT: c_uint = 0x40;

#[repr(C)]
pub struct dvb_frontend_info {
    pub name: [u8; 128],
    pub fe_type: c_int,
    pub frequency_min: u32,
    pub frequency_max: u32,
    pub frequency_stepsize: u32,
    pub frequency_tolerance: u32,
    pub symbol_rate_min: u32,
    pub symbol_rate_max: u32,
    pub symbol_rate_tolerance: u32,
    pub notifier_delay: u32,
    pub caps: c_uint,
}

impl Default for dvb_frontend_info {
    fn default() -> Self {
        // SAFETY: all fields are POD (u8/u32/i32) — all-zero is a valid state.
        unsafe { core::mem::zeroed() }
    }
}

// ─── DiSEqC ─────────────────────────────────────────────────────────
#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct dvb_diseqc_master_cmd {
    pub msg: [u8; 6],
    pub msg_len: u8,
}

// LNB voltage
pub const SEC_VOLTAGE_13: c_int = 0;
pub const SEC_VOLTAGE_18: c_int = 1;
pub const SEC_VOLTAGE_OFF: c_int = 2;

// 22 kHz tone
pub const SEC_TONE_ON: c_int = 0;
pub const SEC_TONE_OFF: c_int = 1;

// ─── S2API (DVB-S2 and later) ───────────────────────────────────────
pub const DTV_UNDEFINED: u32 = 0;
pub const DTV_TUNE: u32 = 1;
pub const DTV_CLEAR: u32 = 2;
pub const DTV_FREQUENCY: u32 = 3;
pub const DTV_MODULATION: u32 = 4;
pub const DTV_BANDWIDTH_HZ: u32 = 5;
pub const DTV_INVERSION: u32 = 6;
pub const DTV_DISEQC_MASTER: u32 = 7;
pub const DTV_SYMBOL_RATE: u32 = 8;
pub const DTV_INNER_FEC: u32 = 9;
pub const DTV_VOLTAGE: u32 = 10;
pub const DTV_TONE: u32 = 11;
pub const DTV_PILOT: u32 = 12;
pub const DTV_ROLLOFF: u32 = 13;
pub const DTV_DISEQC_SLAVE_REPLY: u32 = 14;
pub const DTV_FE_CAPABILITY_COUNT: u32 = 15;
pub const DTV_FE_CAPABILITY: u32 = 16;
pub const DTV_DELIVERY_SYSTEM: u32 = 17;

// fe_delivery_system
pub const SYS_UNDEFINED: u32 = 0;
pub const SYS_DVBC_ANNEX_AC: u32 = 1;
pub const SYS_DVBC_ANNEX_B: u32 = 2;
pub const SYS_DVBT: u32 = 3;
pub const SYS_DSS: u32 = 4;
pub const SYS_DVBS: u32 = 5;
pub const SYS_DVBS2: u32 = 6;
pub const SYS_ATSC: u32 = 11;

// fe_modulation
pub const MOD_QPSK: u32 = 0;
pub const MOD_QAM_16: u32 = 1;
pub const MOD_QAM_64: u32 = 3;
pub const MOD_QAM_256: u32 = 5;
pub const MOD_QAM_AUTO: u32 = 6;
pub const MOD_8VSB: u32 = 7;
pub const MOD_PSK_8: u32 = 9;

// fe_code_rate
pub const FEC_NONE: u32 = 0;
pub const FEC_1_2: u32 = 1;
pub const FEC_2_3: u32 = 2;
pub const FEC_3_4: u32 = 3;
pub const FEC_4_5: u32 = 4;
pub const FEC_5_6: u32 = 5;
pub const FEC_6_7: u32 = 6;
pub const FEC_7_8: u32 = 7;
pub const FEC_8_9: u32 = 8;
pub const FEC_AUTO: u32 = 9;
pub const FEC_3_5: u32 = 10;
pub const FEC_9_10: u32 = 11;

// fe_rolloff
pub const ROLLOFF_35: u32 = 0;
pub const ROLLOFF_20: u32 = 1;
pub const ROLLOFF_25: u32 = 2;
pub const ROLLOFF_AUTO: u32 = 3;

// fe_pilot
pub const PILOT_ON: u32 = 0;
pub const PILOT_OFF: u32 = 1;
pub const PILOT_AUTO: u32 = 2;

// Size of the union field inside `struct dtv_property`.
// Layout is packed: cmd(4) + reserved[3](12) + union + result(4).
// Union max is the `buffer` variant: data[32] + len(4) + reserved1[3](12) + ptr.
// Pointer size depends on the target.
#[cfg(target_pointer_width = "32")]
pub const DTV_PROPERTY_UNION_SIZE: usize = 52;
#[cfg(target_pointer_width = "64")]
pub const DTV_PROPERTY_UNION_SIZE: usize = 56;

#[repr(C, packed)]
pub struct dtv_property {
    pub cmd: u32,
    pub reserved: [u32; 3],
    pub u: [u8; DTV_PROPERTY_UNION_SIZE],
    pub result: i32,
}

impl dtv_property {
    /// Build a property with a plain `u32` payload (the common case for
    /// DTV_FREQUENCY, DTV_MODULATION, DTV_SYMBOL_RATE …).
    pub fn u32_value(cmd: u32, data: u32) -> Self {
        let mut p = Self {
            cmd,
            reserved: [0; 3],
            u: [0; DTV_PROPERTY_UNION_SIZE],
            result: 0,
        };
        p.u[0..4].copy_from_slice(&data.to_ne_bytes());
        p
    }

    /// Command-only property (DTV_CLEAR, DTV_TUNE).
    pub fn cmd_only(cmd: u32) -> Self {
        Self {
            cmd,
            reserved: [0; 3],
            u: [0; DTV_PROPERTY_UNION_SIZE],
            result: 0,
        }
    }
}

#[repr(C)]
pub struct dtv_properties {
    pub num: u32,
    pub props: *mut dtv_property,
}

// ─── ioctl wrappers ─────────────────────────────────────────────────
// Magic: 'o' = 0x6F for both DVB frontend and demux.

// FE_GET_INFO = _IOR('o', 61, dvb_frontend_info)
nix::ioctl_read!(fe_get_info, b'o', 61, dvb_frontend_info);

// FE_DISEQC_SEND_MASTER_CMD = _IOW('o', 63, dvb_diseqc_master_cmd)
nix::ioctl_write_ptr!(fe_diseqc_send_master_cmd, b'o', 63, dvb_diseqc_master_cmd);

// FE_SET_TONE = _IO('o', 66) with int arg (fe_sec_tone_mode)
nix::ioctl_write_int_bad!(fe_set_tone, nix::request_code_none!(b'o', 66));

// FE_SET_VOLTAGE = _IO('o', 67) with int arg (fe_sec_voltage)
nix::ioctl_write_int_bad!(fe_set_voltage, nix::request_code_none!(b'o', 67));

// FE_READ_STATUS = _IOR('o', 69, fe_status_t=uint)
nix::ioctl_read!(fe_read_status, b'o', 69, c_uint);

// FE_READ_BER = _IOR('o', 70, uint32_t)
nix::ioctl_read!(fe_read_ber, b'o', 70, u32);

// FE_READ_SIGNAL_STRENGTH = _IOR('o', 71, uint16_t)
nix::ioctl_read!(fe_read_signal_strength, b'o', 71, u16);

// FE_READ_SNR = _IOR('o', 72, uint16_t)
nix::ioctl_read!(fe_read_snr, b'o', 72, u16);

// FE_READ_UNCORRECTED_BLOCKS = _IOR('o', 73, uint32_t)
nix::ioctl_read!(fe_read_uncorrected_blocks, b'o', 73, u32);

// FE_SET_PROPERTY = _IOW('o', 82, dtv_properties)
nix::ioctl_write_ptr!(fe_set_property, b'o', 82, dtv_properties);

// FE_GET_PROPERTY = _IOR('o', 83, dtv_properties)
nix::ioctl_read!(fe_get_property, b'o', 83, dtv_properties);

// ─── Demux (linux/dvb/dmx.h) ────────────────────────────────────────
pub const DMX_FILTER_SIZE: usize = 16;

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct dmx_filter {
    pub filter: [u8; DMX_FILTER_SIZE],
    pub mask: [u8; DMX_FILTER_SIZE],
    pub mode: [u8; DMX_FILTER_SIZE],
}

#[repr(C)]
pub struct dmx_sct_filter_params {
    pub pid: u16,
    pub filter: dmx_filter,
    pub timeout: u32,
    pub flags: u32,
}

pub const DMX_CHECK_CRC: u32 = 1;
pub const DMX_ONESHOT: u32 = 2;
pub const DMX_IMMEDIATE_START: u32 = 4;

// DMX_START = _IO('o', 41)
nix::ioctl_none!(dmx_start, b'o', 41);

// DMX_STOP = _IO('o', 42)
nix::ioctl_none!(dmx_stop, b'o', 42);

// DMX_SET_FILTER = _IOW('o', 43, dmx_sct_filter_params)
nix::ioctl_write_ptr!(dmx_set_filter, b'o', 43, dmx_sct_filter_params);

// DMX_SET_BUFFER_SIZE = _IO('o', 45) with unsigned long
nix::ioctl_write_int_bad!(dmx_set_buffer_size, nix::request_code_none!(b'o', 45));