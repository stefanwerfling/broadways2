use std::sync::Arc;

use anyhow::Context;

mod api;
mod config;
mod dvb;
mod error;

use crate::config::Config;

fn main() -> anyhow::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let cfg = Config::from_env();
    log::info!("broadwayd {} starting on {}", env!("CARGO_PKG_VERSION"), cfg.bind);

    let server = tiny_http::Server::http(&cfg.bind)
        .map_err(|e| anyhow::anyhow!("HTTP server failed to bind: {e}"))?;

    let cfg = Arc::new(cfg);
    for request in server.incoming_requests() {
        let cfg = Arc::clone(&cfg);
        // Sync model: one request at a time. Enough for M1/M2.
        // From M4 (streaming) we'll switch to thread-per-request.
        if let Err(e) = api::route(request, &cfg).context("route failed") {
            log::error!("{e:#}");
        }
    }
    Ok(())
}