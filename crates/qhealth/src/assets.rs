//! Embedded assets: hashed CSS and JS under `/assets/`, fixed names from
//! `web/static/` at the root (`/favicon.svg`, `/robots.txt`).

use std::collections::HashMap;

use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, ETAG, IF_NONE_MATCH};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};

include!(concat!(env!("OUT_DIR"), "/assets.rs"));

pub const IMMUTABLE: &str = "public, max-age=31536000, immutable";
pub const FIXED: &str = "public, max-age=86400";

struct Asset {
    content_type: &'static str,
    bytes: &'static [u8],
    hashed: bool,
}

/// Lookup tables built once at start.
pub struct Assets {
    by_served: HashMap<&'static str, Asset>,
    url_of: HashMap<&'static str, String>,
}

impl Assets {
    pub fn new() -> Self {
        let mut by_served = HashMap::new();
        let mut url_of = HashMap::new();
        for &(logical, served, content_type, bytes) in ASSETS {
            let hashed = !logical.starts_with("static/");
            by_served.insert(
                served,
                Asset {
                    content_type,
                    bytes,
                    hashed,
                },
            );
            let url = if hashed {
                format!("/assets/{served}")
            } else {
                format!("/{served}")
            };
            url_of.insert(logical, url);
        }
        Self { by_served, url_of }
    }

    /// URL of a logical asset (`css/app.css`). Panics on an unknown name:
    /// templates name assets statically and the page tests render them all.
    pub fn url(&self, logical: &str) -> &str {
        self.url_of
            .get(logical)
            .unwrap_or_else(|| panic!("unknown asset {logical}"))
    }

    /// Serves a hashed asset by its served name.
    pub fn hashed(&self, name: &str, req: &HeaderMap) -> Response {
        match self.by_served.get(name) {
            Some(a) if a.hashed => respond(a, IMMUTABLE, req),
            _ => not_found(),
        }
    }

    /// Serves a fixed-name file from `web/static/`.
    pub fn fixed(&self, name: &str, req: &HeaderMap) -> Response {
        match self.by_served.get(name) {
            Some(a) if !a.hashed => respond(a, FIXED, req),
            _ => not_found(),
        }
    }
}

impl Default for Assets {
    fn default() -> Self {
        Self::new()
    }
}

fn respond(a: &Asset, cache: &'static str, req: &HeaderMap) -> Response {
    let etag = format!("\"{:x}\"", fnv(a.bytes));
    let mut headers = HeaderMap::new();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static(a.content_type));
    headers.insert(CACHE_CONTROL, HeaderValue::from_static(cache));
    if let Ok(v) = HeaderValue::from_str(&etag) {
        headers.insert(ETAG, v);
    }
    if req.get(IF_NONE_MATCH).and_then(|v| v.to_str().ok()) == Some(etag.as_str()) {
        return (StatusCode::NOT_MODIFIED, headers).into_response();
    }
    (headers, a.bytes).into_response()
}

fn not_found() -> Response {
    (
        StatusCode::NOT_FOUND,
        [(CACHE_CONTROL, "no-store")],
        "not found",
    )
        .into_response()
}

/// FNV-1a, enough for an ETag of a file that never changes within a build.
fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}
