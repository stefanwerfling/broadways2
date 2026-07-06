use std::env;

pub struct Config {
    pub bind: String,
    pub dvb_adapter: u8,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            bind: env::var("BROADWAYD_BIND").unwrap_or_else(|_| "0.0.0.0:8080".to_string()),
            dvb_adapter: env::var("BROADWAYD_DVB_ADAPTER")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(0),
        }
    }
}