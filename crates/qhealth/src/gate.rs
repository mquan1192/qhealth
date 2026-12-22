//! The password in front of the medicine pages (`/thuoc`).
//!
//! A light lock, asked for by the owner when the site became public: it keeps
//! passers-by from browsing medicines. It protects no secret (the texts are in
//! this public repository), unlike the vault in [`crate::vault_web`].
//!
//! - The password comes from [`ENV`] only. Without it the pages stay closed.
//! - One random key per process is the proof of a visitor who knew the
//!   password; a restart asks everybody again.
//! - Wrong passwords are counted for the whole site in memory: after
//!   [`MAX_WRONG`] within [`WINDOW`], nothing is accepted until it has passed.
//!   Visitors who are already in stay in.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use askama::Template;
use axum::Form;
use axum::http::header::{CACHE_CONTROL, LOCATION, SET_COOKIE};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Deserialize;

use crate::app::{Site, cookie, html, is_local_path};
use crate::pages::{Chrome, chrome};
use crate::vault_web::{forbidden, locked_text, same_origin};

/// The environment variable with the password (`/etc/qhome/health.env`).
pub const ENV: &str = "QHEALTH_MEDICINE_PASSWORD";
/// For every answer that depends on the lock: no shared cache may keep it.
pub const CACHE: &str = "private, no-store";
const MAX_WRONG: u32 = 10;
const WINDOW: Duration = Duration::from_secs(10 * 60);
const REMEMBER_SECS: u64 = 30 * 24 * 3600;

pub struct Gate {
    password: Option<String>,
    key: String,
    secure: bool,
    /// Wrong passwords in the current window, and when it began.
    wrong: Mutex<Option<(Instant, u32)>>,
}

impl Gate {
    pub fn new(password: Option<String>, secure: bool) -> Result<Self, String> {
        let mut raw = [0u8; 32];
        qhealth_vault::random(&mut raw).map_err(|e| e.to_string())?;
        Ok(Self {
            password: password
                .map(|p| p.trim().to_owned())
                .filter(|p| !p.is_empty()),
            key: raw.iter().map(|b| format!("{b:02x}")).collect(),
            secure,
            wrong: Mutex::new(None),
        })
    }

    fn cookie_name(&self) -> &'static str {
        if self.secure {
            "__Host-qh_thuoc"
        } else {
            "qh_thuoc"
        }
    }

    /// Whether this visitor has given the password.
    pub fn open(&self, headers: &HeaderMap) -> bool {
        self.password.is_some()
            && cookie(headers, self.cookie_name()).is_some_and(|c| same(c, &self.key))
    }

    /// Checks one password. `Err` is the wait in seconds.
    fn check(&self, given: &str) -> Result<bool, u64> {
        let Some(password) = &self.password else {
            return Ok(false);
        };
        let mut wrong = self.wrong.lock().unwrap_or_else(|e| e.into_inner());
        let (since, n) = match *wrong {
            Some((t, n)) if t.elapsed() < WINDOW => (t, n),
            _ => (Instant::now(), 0),
        };
        if n >= MAX_WRONG {
            return Err(WINDOW.saturating_sub(since.elapsed()).as_secs().max(1));
        }
        if same(given.trim(), password) {
            return Ok(true);
        }
        *wrong = Some((since, n + 1));
        Ok(false)
    }

    /// The cookie of a visitor who gave the password, for tests.
    #[cfg(test)]
    pub fn inside(&self) -> String {
        format!("{}={}", self.cookie_name(), self.key)
    }

    fn set_cookie(&self) -> HeaderValue {
        let secure = if self.secure { "; Secure" } else { "" };
        // Lax, so that a link from a chat to a medicine page works.
        HeaderValue::from_str(&format!(
            "{}={}; Path=/; Max-Age={REMEMBER_SECS}; HttpOnly; SameSite=Lax{secure}",
            self.cookie_name(),
            self.key
        ))
        .expect("ascii cookie")
    }
}

/// Compares without stopping at the first difference.
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |d, (x, y)| d | (x ^ y)) == 0
}

#[derive(Template)]
#[template(path = "medicine_locked.html")]
struct LockedPage<'a> {
    page: Chrome<'a>,
    configured: bool,
    message: String,
    /// Where to go after the password, with the language.
    back: String,
}

/// The password form instead of a medicine page. It says nothing about the
/// page behind it, not even whether it exists.
pub fn ask(s: &Site, status: StatusCode, message: &str, back: &str) -> Response {
    let mut page = chrome(
        s,
        "Tra cứu thuốc đang khoá",
        "Mục thuốc cần mật khẩu để xem.",
        "thuoc",
        "/thuoc",
    );
    page.noindex = true;
    let back = if is_local_path(back) {
        back.to_owned()
    } else {
        format!("{}/thuoc", s.lang.base())
    };
    let body = LockedPage {
        page,
        configured: s.gate.password.is_some(),
        message: s.lib().t(message).to_owned(),
        back,
    };
    noindex(html(status, body.render(), CACHE))
}

/// Keeps a page behind the lock out of search engines.
pub fn noindex(mut res: Response) -> Response {
    res.headers_mut().insert(
        "x-robots-tag",
        HeaderValue::from_static("noindex, nofollow"),
    );
    res
}

#[derive(Deserialize)]
pub struct PasswordForm {
    #[serde(default)]
    mat_khau: String,
    #[serde(default)]
    ve: String,
}

/// `POST /thuoc/mo-khoa`.
pub async fn unlock(s: Site, Form(form): Form<PasswordForm>) -> Response {
    if !same_origin(&s) {
        return forbidden(s.lib());
    }
    match s.gate.check(&form.mat_khau) {
        Err(secs) => {
            let text = locked_text(s.lib(), secs);
            ask(&s, StatusCode::TOO_MANY_REQUESTS, &text, &form.ve)
        }
        Ok(false) => ask(
            &s,
            StatusCode::UNAUTHORIZED,
            "Sai mật khẩu. Thử lại.",
            &form.ve,
        ),
        Ok(true) => {
            let list = format!("{}/thuoc", s.lang.base());
            let to = Some(form.ve.as_str())
                .filter(|p| is_local_path(p))
                .and_then(|p| HeaderValue::from_str(p).ok())
                .or_else(|| HeaderValue::from_str(&list).ok());
            let mut res = StatusCode::SEE_OTHER.into_response();
            let h = res.headers_mut();
            if let Some(to) = to {
                h.insert(LOCATION, to);
            }
            h.insert(SET_COOKIE, s.gate.set_cookie());
            h.insert(CACHE_CONTROL, HeaderValue::from_static(CACHE));
            res
        }
    }
}
