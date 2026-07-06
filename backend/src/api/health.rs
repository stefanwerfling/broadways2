use serde::Serialize;

use super::JsonResponse;

#[derive(Serialize)]
struct Health {
    status: &'static str,
    service: &'static str,
    version: &'static str,
}

pub fn handle() -> JsonResponse {
    JsonResponse::from(&Health {
        status: "ok",
        service: "broadwayd",
        version: env!("CARGO_PKG_VERSION"),
    })
    .expect("static payload always serializes")
}