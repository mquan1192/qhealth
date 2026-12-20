//! Router, shared state and response helpers.

use std::sync::Arc;

use axum::Router;
use axum::extract::{Path, Query, Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, COOKIE, LOCATION, SET_COOKIE};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use qhealth_content::Library;
use serde::Deserialize;
use tower_http::compression::CompressionLayer;

use crate::assets::Assets;
use crate::config::Config;
use crate::vault_web::VaultRuntime;
use crate::{pages, vault_web};

/// Content Security Policy for every response. No inline script or style;
/// the only third party is the YouTube no-cookie player, loaded on click.
pub const CSP: &str = "default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; \
font-src 'self'; connect-src 'self'; frame-src https://www.youtube-nocookie.com; object-src 'none'; \
base-uri 'none'; form-action 'self'; frame-ancestors 'none'";

pub struct AppState {
    pub lib: Library,
    pub cfg: Config,
    pub assets: Assets,
    pub vault: Option<VaultRuntime>,
}

pub type Shared = Arc<AppState>;

pub fn router(state: Shared) -> Router {
    Router::new()
        .route("/", get(pages::home))
        .route("/dinh-duong", get(pages::nutrients))
        .route("/dinh-duong/{slug}", get(pages::nutrient))
        .route("/thuc-pham", get(pages::foods))
        .route("/thuc-pham/{slug}", get(pages::food))
        .route("/theo-tuoi", get(pages::stages))
        .route("/theo-tuoi/{slug}", get(pages::stage))
        .route("/thuoc", get(pages::medicines))
        .route("/thuoc/{slug}", get(pages::medicine))
        .route("/thuc-pham-chuc-nang", get(pages::supplements))
        .route("/thuc-pham-chuc-nang/{slug}", get(pages::supplement))
        .route("/bac-si", get(pages::videos))
        .route("/bo-y-te", get(pages::moh))
        .route("/huong-dan/{slug}", get(pages::guide))
        .route("/bmi", get(pages::bmi))
        .route("/nguon", get(pages::sources))
        .route("/tim-kiem", get(pages::search))
        .route("/api/search.json", get(pages::search_index))
        .route("/don-thuoc", get(vault_web::show))
        .route("/don-thuoc/mo-khoa", post(vault_web::unlock))
        .route("/don-thuoc/khoa", post(vault_web::lock))
        .route("/giao-dien", get(theme))
        .route(
            "/healthz",
            get(|| async { ([(CACHE_CONTROL, "no-store")], "ok") }),
        )
        .route("/assets/{name}", get(asset))
        .route("/{name}", get(fixed_file))
        .fallback(pages::not_found)
        .layer(CompressionLayer::new())
        .layer(middleware::from_fn(security_headers))
        .with_state(state)
}

async fn security_headers(req: Request, next: Next) -> Response {
    let mut res = next.run(req).await;
    let h = res.headers_mut();
    let set = |h: &mut HeaderMap, name: &'static str, value: &'static str| {
        h.entry(HeaderName::from_static(name))
            .or_insert(HeaderValue::from_static(value));
    };
    set(h, "content-security-policy", CSP);
    set(h, "x-content-type-options", "nosniff");
    set(h, "referrer-policy", "strict-origin-when-cross-origin");
    set(h, "x-frame-options", "DENY");
    set(h, "cross-origin-opener-policy", "same-origin");
    set(
        h,
        "permissions-policy",
        "camera=(), microphone=(), geolocation=(), payment=(), usb=()",
    );
    res
}

async fn asset(State(s): State<Shared>, Path(name): Path<String>, headers: HeaderMap) -> Response {
    s.assets.hashed(&name, &headers)
}

async fn fixed_file(
    State(s): State<Shared>,
    Path(name): Path<String>,
    headers: HeaderMap,
) -> Response {
    let res = s.assets.fixed(&name, &headers);
    if res.status() == StatusCode::NOT_FOUND {
        return pages::not_found(State(s), headers).await;
    }
    res
}

#[derive(Deserialize)]
pub struct ThemeQuery {
    chon: String,
    #[serde(default)]
    ve: String,
}

/// `/giao-dien?chon=light|dark|auto&ve=/path`: remembers the theme in a
/// cookie and goes back. Works without JavaScript; the toggle script calls
/// the same cookie logic client-side.
async fn theme(Query(q): Query<ThemeQuery>) -> Response {
    let back = if is_local_path(&q.ve) {
        q.ve.as_str()
    } else {
        "/"
    };
    let cookie = match q.chon.as_str() {
        "light" | "dark" => format!(
            "qh_theme={}; Path=/; Max-Age=31536000; SameSite=Lax",
            q.chon
        ),
        _ => "qh_theme=; Path=/; Max-Age=0; SameSite=Lax".to_owned(),
    };
    let mut res = StatusCode::SEE_OTHER.into_response();
    if let (Ok(c), Ok(l)) = (HeaderValue::from_str(&cookie), HeaderValue::from_str(back)) {
        res.headers_mut().insert(SET_COOKIE, c);
        res.headers_mut().insert(LOCATION, l);
    }
    res
}

/// A same-site path for a redirect: starts with `/`, the next character is
/// not `/` or `\\`, and every character is printable ASCII without spaces
/// (browsers drop tabs and newlines, which would turn `/\t/host` into `//host`).
pub fn is_local_path(p: &str) -> bool {
    let b = p.as_bytes();
    b.first() == Some(&b'/')
        && !matches!(b.get(1), Some(b'/' | b'\\'))
        && b.len() <= 512
        && b.iter().all(|c| c.is_ascii_graphic() && *c != b'\\')
}

/// Reads one cookie value.
pub fn cookie<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers
        .get_all(COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|kv| kv.trim().split_once('='))
        .find(|(k, _)| *k == name)
        .map(|(_, v)| v)
}

/// The theme the visitor chose (`light`, `dark`) or `auto`.
pub fn theme_of(headers: &HeaderMap) -> &'static str {
    match cookie(headers, "qh_theme") {
        Some("light") => "light",
        Some("dark") => "dark",
        _ => "auto",
    }
}

/// An HTML response from a rendered template.
pub fn html(
    status: StatusCode,
    body: Result<String, askama::Error>,
    cache: &'static str,
) -> Response {
    match body {
        Ok(body) => (
            status,
            [
                (CONTENT_TYPE, "text/html; charset=utf-8"),
                (CACHE_CONTROL, cache),
                // The theme cookie changes the HTML (`data-theme`).
                (axum::http::header::VARY, "Cookie"),
            ],
            body,
        )
            .into_response(),
        Err(e) => {
            eprintln!("template error: {e}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                [(CACHE_CONTROL, "no-store")],
                "Lỗi hiển thị trang.",
            )
                .into_response()
        }
    }
}
