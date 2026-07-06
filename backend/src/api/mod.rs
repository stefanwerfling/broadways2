use std::sync::Arc;

use serde::{de::DeserializeOwned, Serialize};
use tiny_http::{Header, Method, Request, Response, StatusCode};

use crate::config::Config;
use crate::error::ApiError;

mod frontend;
mod health;
mod tune;

/// Central dispatch. Register new endpoints here.
pub fn route(mut request: Request, cfg: &Arc<Config>) -> anyhow::Result<()> {
    let method = request.method().clone();
    let url = request.url().to_string();
    log::debug!("{} {}", method, url);

    let result: Result<JsonResponse, ApiError> = match (&method, url.as_str()) {
        (Method::Get, "/api/v2/health") => Ok(health::handle()),
        (Method::Get, path) if path.starts_with("/api/v2/dvb/frontend/") => {
            frontend::route(cfg, path)
        }
        (Method::Post, path) if path.starts_with("/api/v2/dvb/frontend/") => {
            route_post_frontend(cfg, path, &mut request)
        }
        _ => Err(ApiError::NotFound),
    };

    match result {
        Ok(response) => send_json(request, 200, &response.body),
        Err(err) => {
            log::warn!("{method} {url} → {err}");
            let body = ErrorBody {
                error: err.to_string(),
            };
            send_json(request, err.status_code(), &body)
        }
    }
}

/// Handler payload before serialization.
pub struct JsonResponse {
    pub body: serde_json::Value,
}

impl JsonResponse {
    pub fn from<T: Serialize>(v: &T) -> Result<Self, ApiError> {
        Ok(Self {
            body: serde_json::to_value(v).map_err(|e| ApiError::Internal(e.into()))?,
        })
    }
}

fn route_post_frontend(
    cfg: &Arc<Config>,
    path: &str,
    request: &mut Request,
) -> Result<JsonResponse, ApiError> {
    let tail = path
        .strip_prefix("/api/v2/dvb/frontend/")
        .ok_or(ApiError::NotFound)?;
    let (n_str, action) = tail.split_once('/').ok_or(ApiError::NotFound)?;
    let n: u8 = n_str.parse().map_err(|_| ApiError::NotFound)?;
    match action {
        "tune" => {
            let params = read_json_body(request)?;
            tune::handle(cfg, n, params)
        }
        _ => Err(ApiError::NotFound),
    }
}

fn read_json_body<T: DeserializeOwned>(request: &mut Request) -> Result<T, ApiError> {
    serde_json::from_reader(request.as_reader())
        .map_err(|e| ApiError::Internal(anyhow::anyhow!("invalid JSON body: {e}")))
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

fn send_json<T: Serialize>(request: Request, status: u16, body: &T) -> anyhow::Result<()> {
    let json = serde_json::to_vec(body)?;
    let header = Header::from_bytes(&b"Content-Type"[..], &b"application/json; charset=utf-8"[..])
        .expect("valid header");
    let response = Response::from_data(json)
        .with_status_code(StatusCode(status.into()))
        .with_header(header);
    request.respond(response)?;
    Ok(())
}