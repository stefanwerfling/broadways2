use std::sync::Arc;

use serde::Serialize;

use super::JsonResponse;
use crate::config::Config;
use crate::dvb::frontend::FrontendDevice;
use crate::error::ApiError;

/// `/api/v2/dvb/frontend/{n}/info`
/// `/api/v2/dvb/frontend/{n}/status`
pub fn route(cfg: &Arc<Config>, path: &str) -> Result<JsonResponse, ApiError> {
    let tail = path
        .strip_prefix("/api/v2/dvb/frontend/")
        .ok_or(ApiError::NotFound)?;
    let (n_str, action) = tail.split_once('/').ok_or(ApiError::NotFound)?;
    let n: u8 = n_str
        .parse()
        .map_err(|_| ApiError::NotFound)?;

    let fe = FrontendDevice::open(cfg.dvb_adapter, n)
        .map_err(|e| ApiError::DvbUnavailable(e.to_string()))?;

    match action {
        "info" => JsonResponse::from(&FrontendInfoDto::from(fe.info().map_err(box_err)?)),
        "status" => JsonResponse::from(&FrontendStatusDto::from(fe.status().map_err(box_err)?)),
        _ => Err(ApiError::NotFound),
    }
}

fn box_err(e: anyhow::Error) -> ApiError {
    ApiError::Internal(e)
}

#[derive(Serialize)]
struct FrontendInfoDto {
    name: String,
    kind: &'static str,
    frequency_min_hz: u32,
    frequency_max_hz: u32,
    symbol_rate_min: u32,
    symbol_rate_max: u32,
    caps: Vec<&'static str>,
}

impl From<crate::dvb::frontend::FrontendInfo> for FrontendInfoDto {
    fn from(v: crate::dvb::frontend::FrontendInfo) -> Self {
        Self {
            name: v.name,
            kind: match v.kind {
                crate::dvb::frontend::FrontendKind::DvbS => "DVB-S",
                crate::dvb::frontend::FrontendKind::DvbT => "DVB-T",
                crate::dvb::frontend::FrontendKind::DvbC => "DVB-C",
                crate::dvb::frontend::FrontendKind::Atsc => "ATSC",
            },
            frequency_min_hz: v.frequency_min_hz,
            frequency_max_hz: v.frequency_max_hz,
            symbol_rate_min: v.symbol_rate_min,
            symbol_rate_max: v.symbol_rate_max,
            caps: v.caps,
        }
    }
}

#[derive(Serialize)]
struct FrontendStatusDto {
    has_signal: bool,
    has_carrier: bool,
    has_viterbi: bool,
    has_sync: bool,
    has_lock: bool,
    signal_strength_pct: u8,
    snr_pct: u8,
    ber: u32,
    uncorrected_blocks: u32,
}

impl From<crate::dvb::frontend::FrontendStatus> for FrontendStatusDto {
    fn from(v: crate::dvb::frontend::FrontendStatus) -> Self {
        Self {
            has_signal: v.has_signal,
            has_carrier: v.has_carrier,
            has_viterbi: v.has_viterbi,
            has_sync: v.has_sync,
            has_lock: v.has_lock,
            signal_strength_pct: v.signal_strength_pct,
            snr_pct: v.snr_pct,
            ber: v.ber,
            uncorrected_blocks: v.uncorrected_blocks,
        }
    }
}