//! Router, shared state and response helpers.

use std::convert::Infallible;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use axum::Router;
use axum::extract::{ConnectInfo, FromRequestParts, OriginalUri, Path, Query, Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, COOKIE, LOCATION, SET_COOKIE};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode, Uri};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{any, get, post, put};
use qhealth_content::{Lang, Library};
use serde::Deserialize;
use tower_http::compression::CompressionLayer;

use crate::account::{self, Account};
use crate::assets::Assets;
use crate::config::Config;
use crate::gate::{self, Gate};
use crate::recipes::Pictures;
use crate::sun::{self, Sun};
use crate::vault_web::VaultRuntime;
use crate::{pages, recipe_list, recipes, vault_web};

/// Content Security Policy for every response. No inline script or style;
/// the only third party is the YouTube no-cookie player, loaded on click.
pub const CSP: &str = "default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; \
font-src 'self'; connect-src 'self'; frame-src https://www.youtube-nocookie.com; object-src 'none'; \
base-uri 'none'; form-action 'self'; frame-ancestors 'none'";

pub struct AppState {
    /// The content in every shown language, in the order of [`Lang::SHOWN`].
    pub libs: Vec<Library>,
    pub cfg: Config,
    pub assets: Assets,
    pub vault: Option<VaultRuntime>,
    /// The password of the medicine pages.
    pub gate: Gate,
    /// The password in front of the vault, before its PIN.
    pub vault_gate: Gate,
    /// Sign-in and the kept dishes; `None` when it is not set up.
    pub account: Option<Account>,
    pub pictures: Pictures,
}

impl AppState {
    pub fn lib(&self, lang: Lang) -> &Library {
        self.libs
            .iter()
            .find(|l| l.lang == lang)
            .unwrap_or(&self.libs[0])
    }
}

pub type Shared = Arc<AppState>;

/// One visit to a page: the shared state, the language of the address and
/// the request headers.
pub struct Site {
    state: Shared,
    pub lang: Lang,
    pub headers: HeaderMap,
    /// The visitor's address, only to slow down guessing.
    pub client: Option<IpAddr>,
}

impl Site {
    /// The content in the language of the page.
    pub fn lib(&self) -> &Library {
        self.state.lib(self.lang)
    }

    /// The place of the switch, the theme it gives now, and today's sun for the
    /// script that changes the theme while the page stays open.
    pub fn theme(&self) -> (&'static str, &'static str, Sun) {
        let now = sun::now();
        let sun = Sun::on(now);
        let choice = choice_of(&self.headers);
        let theme = if choice == "auto" {
            sun.theme(now)
        } else {
            choice
        };
        (choice, theme, sun)
    }

    pub fn shared(&self) -> Shared {
        self.state.clone()
    }

    #[cfg(test)]
    pub fn for_test(state: Shared, headers: HeaderMap) -> Self {
        Self {
            state,
            lang: Lang::Vi,
            headers,
            client: None,
        }
    }
}

impl std::ops::Deref for Site {
    type Target = AppState;

    fn deref(&self) -> &AppState {
        &self.state
    }
}

impl FromRequestParts<Shared> for Site {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, state: &Shared) -> Result<Self, Infallible> {
        // Under `nest` the inner routes see the path without `/en`.
        let uri = parts
            .extensions
            .get::<OriginalUri>()
            .map_or(&parts.uri, |u| &u.0);
        Ok(Self {
            state: state.clone(),
            lang: Lang::of_path(uri.path()),
            headers: parts.headers.clone(),
            client: client(
                parts
                    .extensions
                    .get::<ConnectInfo<SocketAddr>>()
                    .map(|c| c.0.ip()),
                &parts.headers,
            ),
        })
    }
}

/// The address of the visitor. The reverse proxy on this machine names it in
/// `CF-Connecting-IP`; from anywhere else the header proves nothing.
fn client(peer: Option<IpAddr>, headers: &HeaderMap) -> Option<IpAddr> {
    let peer = peer?;
    if !peer.to_canonical().is_loopback() {
        return Some(peer);
    }
    headers
        .get("cf-connecting-ip")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.trim().parse().ok())
        .or(Some(peer))
}

/// The pages, the same for every language.
fn site() -> Router<Shared> {
    Router::new()
        .route("/dinh-duong", get(pages::nutrients))
        .route("/dinh-duong/{slug}", get(pages::nutrient))
        .route("/thuc-pham", get(pages::foods))
        .route("/thuc-pham/{slug}", get(pages::food))
        .route("/mon-an", get(pages::dishes))
        .route("/mon-an/{slug}", get(pages::dish))
        .route("/nau-an", get(recipe_list::list))
        .route("/nau-an/{slug}", get(recipes::show))
        .route("/nau-an/{slug}/cong-thuc.png", get(recipes::picture))
        .route("/nau-an/{slug}/xem-truoc.png", get(recipes::preview))
        .route("/benh", get(pages::conditions))
        .route("/muc", get(pages::sections))
        .route("/theo-tuoi", get(pages::stages))
        .route("/theo-tuoi/{slug}", get(pages::stage))
        .route("/thuoc", get(pages::medicines))
        .route("/thuoc/{slug}", get(pages::medicine))
        .route("/thuoc/mo-khoa", post(gate::unlock_medicines))
        .route("/thuc-pham-chuc-nang", get(pages::supplements))
        .route("/thuc-pham-chuc-nang/{slug}", get(pages::supplement))
        .route("/bac-si", get(pages::videos))
        .route("/bo-y-te", get(pages::moh))
        .route("/huong-dan/{slug}", get(pages::guide))
        .route("/bmi", get(pages::bmi))
        .route("/nguon", get(pages::sources))
        .route("/tim-kiem", get(pages::search))
        .route("/api/goi-y", get(pages::suggest))
        .route("/mon-cua-toi", get(account::mine))
        .route("/mon-cua-toi/tai-ve", get(account::download))
        .route("/mon-cua-toi/xoa-het", post(account::erase))
        .route("/don-thuoc", get(vault_web::show))
        .route("/don-thuoc/mat-khau", post(gate::unlock_vault))
        .route("/don-thuoc/mo-khoa", post(vault_web::unlock))
        .route("/don-thuoc/khoa", post(vault_web::lock))
}

pub fn router(state: Shared) -> Router {
    let https = state.cfg.public_origin.starts_with("https://");
    let mut router = Router::new().route("/", get(pages::home)).merge(site());
    for lang in Lang::ALL.into_iter().filter(|&l| l != Lang::Vi) {
        let base = lang.base();
        let home = format!("{base}/");
        router = if Lang::SHOWN.contains(&lang) {
            let to = home.clone();
            router
                .route(&home, get(pages::home))
                .route(base, get(|| async move { Redirect::permanent(&to) }))
                .nest(base, site())
        } else {
            let hidden = any(move |uri: Uri| async move { to_vietnamese(base, &uri) });
            router
                .route(base, hidden.clone())
                .route(&home, hidden.clone())
                .route(&format!("{base}/{{*rest}}"), hidden)
        };
    }
    if let Some(a) = &state.account {
        router = router
            .merge(a.qid.routes())
            .route("/api/mon-yeu-thich", get(account::keys))
            .route(
                "/api/mon-yeu-thich/{kind}/{slug}",
                put(account::keep).delete(account::drop_one),
            );
    }
    router
        .route("/giao-dien", get(theme))
        .route(
            "/healthz",
            get(|| async { ([(CACHE_CONTROL, "no-store")], "ok") }),
        )
        .route("/assets/{name}", get(asset))
        .route("/{name}", get(fixed_file))
        .fallback(pages::not_found)
        .layer(CompressionLayer::new())
        .layer(middleware::from_fn(move |req, next| {
            security_headers(https, req, next)
        }))
        .with_state(state)
}

/// An address of a hidden language leads to the same page in Vietnamese. The
/// redirect is temporary, since the language may come back, and keeps the
/// method, so a form sent from a page that was still open works.
fn to_vietnamese(base: &str, uri: &Uri) -> Redirect {
    let all = uri.path_and_query().map_or("/", |p| p.as_str());
    match all.strip_prefix(base) {
        Some(rest) if is_local_path(rest) => Redirect::temporary(rest),
        _ => Redirect::temporary("/"),
    }
}

async fn security_headers(https: bool, req: Request, next: Next) -> Response {
    let mut res = next.run(req).await;
    let h = res.headers_mut();
    let set = |h: &mut HeaderMap, name: &'static str, value: &'static str| {
        h.entry(HeaderName::from_static(name))
            .or_insert(HeaderValue::from_static(value));
    };
    set(h, "content-security-policy", CSP);
    if https {
        set(h, "strict-transport-security", "max-age=31536000");
    }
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
    s.assets.hashed(&name, &headers).await
}

async fn fixed_file(s: Site, Path(name): Path<String>) -> Response {
    let res = s.assets.fixed(&name, &s.headers);
    if res.status() == StatusCode::NOT_FOUND {
        return pages::missing(&s);
    }
    res
}

#[derive(Deserialize)]
pub struct ThemeQuery {
    chon: String,
    #[serde(default)]
    ve: String,
}

/// `/giao-dien?chon=auto|light|dark&ve=/path`: the switch, without JavaScript
/// (`app.js` sets the same cookie). Light and dark stay until the visitor
/// changes them; auto forgets the choice, and the theme follows the sun.
async fn theme(Query(q): Query<ThemeQuery>) -> Response {
    let back = if is_local_path(&q.ve) {
        q.ve.as_str()
    } else {
        "/"
    };
    let cookie = theme_cookie(&q.chon);
    let mut res = StatusCode::SEE_OTHER.into_response();
    if let (Ok(c), Ok(l)) = (HeaderValue::from_str(&cookie), HeaderValue::from_str(back)) {
        res.headers_mut().insert(SET_COOKIE, c);
        res.headers_mut().insert(LOCATION, l);
    }
    res
}

fn theme_cookie(choice: &str) -> String {
    let (value, age) = match choice {
        "light" | "dark" => (choice, 31_536_000),
        _ => ("", 0),
    };
    format!("{THEME_COOKIE}={value}; Path=/; Max-Age={age}; SameSite=Lax")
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

/// Not `qh_theme`: that one, up to 0.1.2, came from a button without "auto",
/// and would keep old visitors from following the sun.
const THEME_COOKIE: &str = "qh_giao_dien";

/// The place of the switch: `light`, `dark`, or `auto` to follow the sun.
fn choice_of(headers: &HeaderMap) -> &'static str {
    match cookie(headers, THEME_COOKIE) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_stays_until_auto() {
        let is = |choice, value: &str, age| {
            let want = format!("qh_giao_dien={value}; Path=/; Max-Age={age}; SameSite=Lax");
            assert_eq!(theme_cookie(choice), want);
        };
        is("dark", "dark", 31_536_000);
        is("light", "light", 31_536_000);
        is("auto", "", 0);
        is("dark; Domain=x", "", 0);

        let mut h = HeaderMap::new();
        assert_eq!(choice_of(&h), "auto");
        h.insert(COOKIE, HeaderValue::from_static("qh_theme=dark"));
        assert_eq!(choice_of(&h), "auto", "the old cookie");
        h.insert(COOKIE, HeaderValue::from_static("qh_giao_dien=dark"));
        assert_eq!(choice_of(&h), "dark");
    }

    #[test]
    fn only_the_proxy_names_the_visitor() {
        let mut h = HeaderMap::new();
        h.insert("cf-connecting-ip", "203.0.113.7".parse().unwrap());
        let ip = |s: &str| Some(s.parse::<IpAddr>().unwrap());
        assert_eq!(client(ip("127.0.0.1"), &h), ip("203.0.113.7"));
        assert_eq!(client(ip("::1"), &h), ip("203.0.113.7"));
        assert_eq!(client(ip("192.0.2.5"), &h), ip("192.0.2.5"));
        assert_eq!(client(ip("127.0.0.1"), &HeaderMap::new()), ip("127.0.0.1"));
        assert_eq!(client(None, &h), None);
    }
}
