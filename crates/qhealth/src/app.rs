//! Router, shared state and response helpers.

use std::convert::Infallible;
use std::sync::Arc;

use axum::Router;
use axum::extract::{FromRequestParts, OriginalUri, Path, Query, Request, State};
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
use crate::recipes::Pictures;
use crate::sun::{self, Sun};
use crate::vault_web::VaultRuntime;
use crate::{pages, recipe_list, recipes, vault_web};

/// Content Security Policy for every response. No inline script or style;
/// the only third party is the YouTube no-cookie player, loaded on click. The
/// other two frame sources are the hidden frame of `/auth/qid.js`, which asks
/// the QHome sign-in whether the visitor is signed in there.
pub const CSP: &str = "default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; \
font-src 'self'; connect-src 'self'; frame-src 'self' https://id.qhome.cloud https://www.youtube-nocookie.com; object-src 'none'; \
base-uri 'none'; form-action 'self'; frame-ancestors 'none'";

pub struct AppState {
    /// The content in every shown language, in the order of [`Lang::SHOWN`].
    pub libs: Vec<Library>,
    pub cfg: Config,
    pub assets: Assets,
    pub vault: Option<VaultRuntime>,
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
        let choice = Look::of(&self.headers).theme;
        let theme = if choice == "auto" {
            sun.theme(now)
        } else {
            choice
        };
        (choice, theme, sun)
    }

    /// The visitor chose large text.
    pub fn large_text(&self) -> bool {
        Look::of(&self.headers).large
    }

    /// Signed in at a QHome site, so most likely here too: the header keeps
    /// the place of the account button instead of "Đăng nhập" until
    /// `/auth/qid.js` knows. Never a proof of anything.
    pub fn likely_signed_in(&self) -> bool {
        self.account.is_some() && cookie(&self.headers, "qid_sso") == Some("1")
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
        })
    }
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
        .route("/co-chu", get(text_size))
        .route("/sitemap.xml", get(pages::sitemap))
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
/// changes them; on auto the theme follows the sun.
async fn theme(s: Site, Query(q): Query<ThemeQuery>) -> Response {
    let look = Look {
        theme: theme_of(&q.chon),
        ..Look::of(&s.headers)
    };
    remember(&look.cookie(&s.cfg), &q.ve)
}

/// `/co-chu?chon=to|thuong&ve=/path`: large or normal text, without JavaScript.
async fn text_size(s: Site, Query(q): Query<ThemeQuery>) -> Response {
    let look = Look {
        large: q.chon == "to",
        ..Look::of(&s.headers)
    };
    remember(&look.cookie(&s.cfg), &q.ve)
}

/// Sets a cookie of the visitor's choice and goes back to the page.
fn remember(cookie: &str, back: &str) -> Response {
    let back = if is_local_path(back) { back } else { "/" };
    let mut res = StatusCode::SEE_OTHER.into_response();
    if let (Ok(c), Ok(l)) = (HeaderValue::from_str(cookie), HeaderValue::from_str(back)) {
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
    cookies(headers, name).next()
}

/// Every value sent under one name: a browser may hold one for the host and
/// one for the whole domain.
fn cookies<'a>(headers: &'a HeaderMap, name: &str) -> impl Iterator<Item = &'a str> {
    headers
        .get_all(COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|kv| kv.trim().split_once('='))
        .filter(move |(k, _)| *k == name)
        .map(|(_, v)| v)
}

/// The choice of theme and text size, one for all QHome sites: two characters,
/// `[ald][01]`. `web/js/qhome-ui.js` reads and writes the same.
const LOOK_COOKIE: &str = "qhome_ui";

/// Up to 0.1.16 this site kept its own two. They count until the visitor
/// presses a switch; nothing writes them any more. Not `qh_theme`: that one, up
/// to 0.1.2, came from a button without "auto".
const OLD_THEME: &str = "qh_giao_dien";
const OLD_TEXT: &str = "qh_co_chu";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Look {
    /// The place of the switch: `light`, `dark`, or `auto` to follow the sun.
    theme: &'static str,
    large: bool,
}

fn theme_of(choice: &str) -> &'static str {
    match choice {
        "light" => "light",
        "dark" => "dark",
        _ => "auto",
    }
}

impl Look {
    fn of(headers: &HeaderMap) -> Self {
        cookies(headers, LOOK_COOKIE)
            .find_map(Self::parse)
            .unwrap_or_else(|| Self {
                theme: theme_of(cookie(headers, OLD_THEME).unwrap_or_default()),
                large: cookie(headers, OLD_TEXT) == Some("to"),
            })
    }

    /// Anything but the two characters counts as no cookie.
    fn parse(value: &str) -> Option<Self> {
        let &[theme, large] = value.as_bytes() else {
            return None;
        };
        Some(Self {
            theme: match theme {
                b'a' => "auto",
                b'l' => "light",
                b'd' => "dark",
                _ => return None,
            },
            large: match large {
                b'0' => false,
                b'1' => true,
                _ => return None,
            },
        })
    }

    fn cookie(self, cfg: &Config) -> String {
        let theme = &self.theme[..1];
        let host = cfg
            .public_origin
            .split_once("://")
            .map_or("", |(_, host)| host);
        let domain = if host == "qhome.cloud" || host.ends_with(".qhome.cloud") {
            "; Domain=qhome.cloud"
        } else {
            ""
        };
        let secure = if cfg.secure_cookies { "; Secure" } else { "" };
        format!(
            "{LOOK_COOKIE}={theme}{}; Path=/; Max-Age=31536000; SameSite=Lax{domain}{secure}",
            u8::from(self.large)
        )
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
                // The choice of theme and text size changes the HTML.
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

    fn look(cookies: &str) -> Look {
        let mut h = HeaderMap::new();
        h.insert(COOKIE, HeaderValue::from_str(cookies).unwrap());
        Look::of(&h)
    }

    #[test]
    fn the_shared_cookie_wins_over_the_old_ones() {
        let is = |theme, large| Look { theme, large };
        assert_eq!(Look::of(&HeaderMap::new()), is("auto", false));
        for (cookies, want) in [
            ("qhome_ui=a0", is("auto", false)),
            ("qhome_ui=l1", is("light", true)),
            ("x=1; qhome_ui=d0", is("dark", false)),
            (
                "qhome_ui=a0; qh_giao_dien=dark; qh_co_chu=to",
                is("auto", false),
            ),
            ("qh_giao_dien=dark; qh_co_chu=to", is("dark", true)),
            // Not the two characters: as if it were not there.
            ("qhome_ui=d; qh_giao_dien=light", is("light", false)),
            ("qhome_ui=dark", is("auto", false)),
            ("qhome_ui=x1", is("auto", false)),
            ("qhome_ui=d2", is("auto", false)),
            ("qhome_ui=; qhome_ui=d1", is("dark", true)),
            ("qh_theme=dark", is("auto", false)),
        ] {
            assert_eq!(look(cookies), want, "{cookies}");
        }
    }

    /// The form of contracts/site.md, rule 13, as `qhome-ui.js` writes it.
    #[test]
    fn the_shared_cookie_is_for_all_qhome_sites() {
        let mut cfg = Config::local();
        let look = Look {
            theme: "dark",
            large: true,
        };
        let local = "qhome_ui=d1; Path=/; Max-Age=31536000; SameSite=Lax";
        assert_eq!(look.cookie(&cfg), local);
        cfg.secure_cookies = true;
        for (origin, domain) in [
            ("https://health.qhome.cloud", "; Domain=qhome.cloud"),
            ("https://notqhome.cloud", ""),
            ("https://health.example", ""),
        ] {
            cfg.public_origin = origin.into();
            assert_eq!(look.cookie(&cfg), format!("{local}{domain}; Secure"));
        }
    }
}
