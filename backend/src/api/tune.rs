use std::sync::Arc;

use serde::Serialize;

use super::JsonResponse;
use crate::config::Config;
use crate::dvb::frontend::FrontendDevice;
use crate::dvb::tune::TuneParams;
use crate::error::ApiError;

#[derive(Serialize)]
struct TuneResult {
    accepted: bool,
    has_lock: bool,
    signal_strength_pct: u8,
    snr_pct: u8,
}

pub fn handle(cfg: &Arc<Config>, n: u8, params: TuneParams) -> Result<JsonResponse, ApiError> {
    let fe = FrontendDevice::open(cfg.dvb_adapter, n)
        .map_err(|e| ApiError::DvbUnavailable(e.to_string()))?;
    fe.tune(&params).map_err(ApiError::from)?;

    let st = fe.status().map_err(ApiError::from)?;
    JsonResponse::from(&TuneResult {
        accepted: true,
        has_lock: st.has_lock,
        signal_strength_pct: st.signal_strength_pct,
        snr_pct: st.snr_pct,
    })
}