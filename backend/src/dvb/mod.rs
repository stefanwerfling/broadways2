//! Low-level Linux DVB API wrapper.
//!
//! Kernel 2.6.21 on the Broadway has S2API backported (otherwise the
//! TDA10071 could not do DVB-S2). We therefore use the property-based
//! API exclusively for tuning; only the older v3 struct for info reads.
//! Header reference: `include/linux/dvb/{frontend,dmx}.h`.

pub mod demux;
pub mod frontend;
pub mod ioctls;
pub mod lnb;
pub mod tune;

pub fn adapter_path(adapter: u8, device: &str, n: u8) -> String {
    format!("/dev/dvb/adapter{adapter}/{device}{n}")
}
