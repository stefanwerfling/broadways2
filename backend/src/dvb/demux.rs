//! Demux device wrapper. Foundation for the PSI scan in M3b.
//!
//! A demux fd carries a single filter (section or PES).
//! For multiple PIDs in parallel, open multiple fds.

use std::fs::OpenOptions;
use std::io::Read;
use std::os::fd::AsRawFd;

use anyhow::{Context, Result};

use super::adapter_path;
use super::ioctls;

pub struct DemuxDevice {
    file: std::fs::File,
}

impl DemuxDevice {
    pub fn open(adapter: u8, n: u8) -> Result<Self> {
        let path = adapter_path(adapter, "demux", n);
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&path)
            .with_context(|| format!("could not open {path}"))?;
        Ok(Self { file })
    }

    /// Set a section filter (used for PAT, PMT, SDT, EIT …).
    /// `table_id` = 0x00 (PAT), 0x02 (PMT), 0x42 (SDT actual), 0x4E–0x6F (EIT).
    pub fn set_section_filter(&self, pid: u16, table_id: u8, timeout_ms: u32) -> Result<()> {
        let mut params = ioctls::dmx_sct_filter_params {
            pid,
            filter: ioctls::dmx_filter::default(),
            timeout: timeout_ms,
            flags: ioctls::DMX_CHECK_CRC | ioctls::DMX_IMMEDIATE_START,
        };
        params.filter.filter[0] = table_id;
        params.filter.mask[0] = 0xFF;

        // SAFETY: params is a valid struct, fd is valid.
        unsafe {
            ioctls::dmx_set_filter(self.file.as_raw_fd(), &params)
                .context("DMX_SET_FILTER failed")?;
        }
        Ok(())
    }

    pub fn stop(&self) -> Result<()> {
        // SAFETY: valid fd.
        unsafe {
            ioctls::dmx_stop(self.file.as_raw_fd()).context("DMX_STOP failed")?;
        }
        Ok(())
    }

    /// Blocking read of a single section. Standard max is 4096 bytes.
    pub fn read_section(&mut self, buf: &mut [u8]) -> Result<usize> {
        let n = self.file.read(buf).context("section read failed")?;
        Ok(n)
    }
}